//! 시나리오. 대화하는 동안 게임은 멈춘다.

use serde::{Deserialize, Serialize};

use crate::castle::Place;
use crate::{chat, clock, crystal, heart, rooms, throne};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Speaker {
    One,
    Two,
    /// 정원 상점의 두더지.
    Keeper,
    /// 원소 도둑.
    Shadow,
    /// 아리 공주. 옥좌에서 싸우는 동안에는 `Boss(Place::Throne)`이다.
    Princess,
    /// 그 층의 보스.
    Boss(Place),
}

/// 말할 때의 표정.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Calm,
    Happy,
    Sad,
    Angry,
}

pub struct Line {
    pub who: Speaker,
    pub mood: Mood,
    pub text: &'static str,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Scene {
    Start,
    /// 흙의 원소를 주웠다. 원소의 옷과 고리를 알려 준다.
    Earth,
    Shop,
    Key,
    Exit,
    /// 층에 처음 들어섰다.
    Enter(Place),
    Boss(Place),
    /// 보스를 이겼다.
    Won(Place),
    Ending,
    /// 말을 걸어서 들은 이야기와 그 번호.
    Chat(Speaker, usize),
    /// 안뜰에 놀러 온 보스가 바라던 원소를 불어 줬다.
    Favor(Place),
}

/// 글자 하나가 나타나는 틱.
const TYPE_TICKS: u32 = 2;
/// 새 원소의 옷을 갈아입는 모습이 대화 상자에 가리지 않게 기다리는 틱.
const DRESS_TICKS: u32 = 100;

pub(crate) const fn say(who: Speaker, text: &'static str) -> Line {
    Line { who, mood: Mood::Calm, text }
}

pub(crate) const fn smile(who: Speaker, text: &'static str) -> Line {
    Line { who, mood: Mood::Happy, text }
}

pub(crate) const fn cry(who: Speaker, text: &'static str) -> Line {
    Line { who, mood: Mood::Sad, text }
}

pub(crate) const fn shout(who: Speaker, text: &'static str) -> Line {
    Line { who, mood: Mood::Angry, text }
}

impl Scene {
    fn lines(self) -> &'static [Line] {
        use Speaker::*;
        match self {
            Scene::Start => const {
                &[
                    say(One, "밤마다 들리던 노래가 며칠째 없더니, 이 구름 위의 성에서 부르던 거였구나. 편지를 다시 읽어 볼게."),
                    say(Princess, "'저는 이 성의 노래지기, 아리라고 합니다. 이 방울이 깨지지 않고 닿았다면 다행입니다.'"),
                    say(Princess, "'흙과 바람과 불과 물이 이 성을 떠받칩니다. 그 값은 삼백 년째, 밤마다 노래 한 곡입니다.'"),
                    cry(Princess, "'두건 쓴 도둑이 원소들을 흩어 놓았고, 저는 지금 유리구슬 안에 있습니다.'"),
                    cry(Princess, "'노래가 끊겨 성이 가라앉고 있습니다. 부디 원소들을 찾아 주십시오. 성문은 열려 있습니다.'"),
                    say(Two, "과장은 없네. 방금도 바닥이 한 뼘 내려앉았어."),
                    say(One, "바람이 멎어서 몸이 무겁고 날개도 안 펴져. 저 문 너머의 종을 울리면 바람이 조금은 돌아온대."),
                    say(One, "그 전에 저 벽. 저기만 빛이 달라. 비눗방울을 불어 보자."),
                ]
            },
            Scene::Earth => const {
                &[
                    say(One, "흙의 원소야. 손을 댔을 뿐인데 옷까지 바뀌었어. 편지 뒷장에 이 얘기가 있었는데."),
                    say(Princess, "'추신. 원소는 힘을 빌려 간 이에게 옷을 지어 줍니다. 옛 언약의 표시이니 놀라지 마십시오.'"),
                    say(Two, "가라앉는 성에서 추신까지 챙겼네. 준비성이 좋아."),
                    say(One, "대롱에서 흙 방울이 나와. 느리고 묵직한데, 늘어선 적을 한 번에 뚫어."),
                    say(One, "대롱 바꾸기를 누르고 있으면 고리가 열려. 그대로 좌우로 움직여서 고르면 돼."),
                ]
            },
            Scene::Shop => const {
                &[
                    say(Keeper, "문도 아니고 벽으로 들어온 손님은 처음이군. 삼백 년 된 벽일세."),
                    say(One, "죄송해요. 벽 빛깔이 달라서 방울을 불어 봤어요. 여기는 어디예요?"),
                    say(Keeper, "가게지. 나는 정원지기 모리. 바람이 멎은 뒤로 손님이라고는 참새뿐이었네."),
                    say(One, "아리 공주님을 찾고 있어요. 혹시 도둑을 보셨어요?"),
                    say(Keeper, "두건 쓴 그림자라면 봤지. 공주님이 노래하는 밤마다 창밖에 서 있더군."),
                    say(One, "쫓아내지 않으셨어요?"),
                    say(Keeper, "나도 듣기만 하던 처지라, 쫓아낼 낯이 없었네."),
                    say(Keeper, "노래가 끝나기 전에 꼭 한 번, 한참을 멎네. 그때마다 그림자가 창에 바짝 붙더군."),
                    say(Keeper, "흙의 원소는 나선 나무 위쪽에 떨어졌네. 아직 못 찾았거든 올라가 보게."),
                    smile(Keeper, "숨은 것을 보려면 돋보기, 높이 뛰려면 장화. 새 대롱도 있네. 외상은 안 되고."),
                ]
            },
            Scene::Key => const {
                &[
                    smile(One, "반쪽 둘이 맞물려서 열쇠가 됐어. 이걸로 위로 가는 문을 열 수 있어."),
                    say(Shadow, "거기서 방울 부는 거, 누구야."),
                    say(Two, "도둑이 먼저 말을 거네."),
                    say(One, "네가 원소를 훔쳤구나. 공주님은 어디 있어?"),
                    say(Shadow, "말 못 해."),
                    say(One, "그건 모른다는 말이 아니네."),
                    shout(Shadow, "원소도 노래도 이제 내 거야. 돌아가."),
                    say(One, "안 돌아가면?"),
                    say(Shadow, "...그럼 올라와 보든가."),
                ]
            },
            Scene::Boss(Place::Garden) => const {
                &[
                    smile(Boss(Place::Garden), "손님이네. 구경은 해도 되는데 말리지는 마. 이 바람, 도둑님이 나한테 맡긴 거거든."),
                    say(Two, "도둑이 맡긴 거면 장물인데."),
                    say(One, "그 바람이 없어서 성이 가라앉고 있어. 돌려줘."),
                    say(Boss(Place::Garden), "산들바람은 아무도 이름을 안 물어. 삼백 년을 불었는데 한 번도."),
                    say(One, "이름이 뭔데?"),
                    shout(Boss(Place::Garden), "팔랑. 봐, 회오리가 되니까 물어보잖아. 그러니까 못 돌려줘!"),
                    shout(One, "온다. 바닥을 훑는 바람은 뛰어넘고, 그림자가 지면 비켜!"),
                ]
            },
            Scene::Won(Place::Garden) => const {
                &[
                    cry(Boss(Place::Garden), "...졌네. 폭풍이 되면 다들 볼 줄 알았는데, 창문부터 닫더라."),
                    say(One, "그 바람개비도 도둑이 준 거야?"),
                    say(Boss(Place::Garden), "아니, 이게 먼저 왔어. 누가 보냈는지는 몰라. 자루에 손때가 묻어 있었어. 돌리니까 바람이 말을 듣더라."),
                    say(Boss(Place::Garden), "바람은 가져가. 대신 이건 알아 둬. 바람은 문을 잠근 집에 머물지 않아. 옛 언약이야."),
                    smile(One, "바람의 옷이야. 바람의 대롱이면 길을 막은 먹구름도 날려 버리겠어."),
                    cry(Princess, "...들리세요...? 아리예요... 발소리가... 가까워졌네요..."),
                    say(Two, "발소리가 거기까지 들리나 봐. 살살 걸을걸 그랬네."),
                    say(One, "바람에 실려 온 목소리라 자꾸 끊겨. 원소를 더 찾으면 제대로 들릴 거야."),
                ]
            },
            Scene::Enter(Place::Hub) => const {
                &[
                    smile(Keeper, "바람이 돌아왔더군. 고맙네. 나는 정원지기 모리. 여기는 성의 안뜰일세."),
                    say(Keeper, "첫 노래지기 벼리가 원소들과 언약을 맺은 지 삼백 년, 노래가 끊긴 밤은 없었네. 며칠 전까지는."),
                    say(One, "남은 원소는 어디 있어요?"),
                    say(Keeper, "불은 태엽 탑, 물은 수정 온실. 어느 쪽을 먼저 가도 되네."),
                    say(One, "도둑은요?"),
                    say(Keeper, "꼭대기에 있네. 그 문은 바람, 불, 물이 모여야 열리지."),
                    say(Keeper, "대롱 바꾸기를 누르고 있으면 고리가 열리네. 그대로 좌우로 움직여 대롱을 고르면 되네. 옷도 따라 바뀌지."),
                    smile(One, "문 앞에서 특수 동작을 누르면 되죠? 다녀올게요."),
                    say(Keeper, "조심하게. ...다녀온다는 말은 오랜만에 듣는군."),
                ]
            },
            Scene::Enter(place) => match place {
                Place::Clock => clock::ENTER,
                Place::Crystal => crystal::ENTER,
                Place::Heart => heart::ENTER,
                Place::Throne => throne::ENTER,
                Place::Rooms => rooms::ENTER,
                _ => &[],
            },
            Scene::Boss(place) => match place {
                Place::Clock => clock::BOSS,
                Place::Crystal => crystal::BOSS,
                Place::Heart => heart::BOSS,
                Place::Throne => throne::BOSS,
                _ => &[],
            },
            Scene::Won(place) => match place {
                Place::Clock => clock::WON,
                Place::Crystal => crystal::WON,
                Place::Heart => heart::WON,
                Place::Throne => throne::WON,
                _ => &[],
            },
            Scene::Ending => throne::ENDING,
            Scene::Chat(who, n) => chat::chats(who)[n].lines,
            Scene::Favor(place) => chat::favor(place),
            Scene::Exit => const {
                &[
                    say(One, "성 안쪽에서 톱니 도는 소리가 나."),
                    say(Two, "바닥은 아직도 내려앉는 중이고."),
                    say(One, "바람 하나로는 성을 못 떠받치나 봐. 불과 물도 저 안에 있을 거야. 들어가자."),
                ]
            },
        }
    }
}

/// 진행 중인 대화.
#[derive(Clone, Debug)]
pub struct Talk {
    pub scene: Scene,
    line: usize,
    /// 말을 시작하기까지 남은 틱. 그동안 대화 상자를 그리지 않는다.
    pub wait: u32,
    pub ticks: u32,
    /// 이 대사가 시작된 뒤 흐른 틱. `ticks`와 달리 글자를 한꺼번에 띄워도 건너뛰지 않는다.
    pub age: u32,
    /// 혼자면 2P의 대사를 건너뛴다.
    solo: bool,
}

impl Talk {
    pub fn new(scene: Scene, solo: bool) -> Self {
        let dressing = matches!(scene, Scene::Earth | Scene::Won(Place::Garden | Place::Clock | Place::Crystal));
        Self { scene, line: 0, wait: if dressing { DRESS_TICKS } else { 0 }, ticks: 0, age: 0, solo }
    }

    /// 할 말이 있는 장면인지.
    pub(crate) fn any(scene: Scene, solo: bool) -> bool {
        Talk::new(scene, solo).spoken().next().is_some()
    }

    pub fn line(&self) -> &'static Line {
        self.spoken().nth(self.line).expect("대사가 남아 있을 때만 대화 중이다")
    }

    /// 말하는 이가 이 장면에서 바로 전에 지은 표정. 처음 말하면 `Calm`이다.
    pub fn before(&self) -> Mood {
        let who = self.line().who;
        self.spoken().take(self.line).filter(|l| l.who == who).last().map_or(Mood::Calm, |l| l.mood)
    }

    fn spoken(&self) -> impl Iterator<Item = &'static Line> + use<> {
        let solo = self.solo;
        self.scene.lines().iter().filter(move |l| !solo || l.who != Speaker::Two)
    }

    /// 지금까지 나타난 글자 수.
    pub fn shown(&self) -> usize {
        (self.ticks / TYPE_TICKS) as usize
    }

    pub fn typed(&self) -> bool {
        self.shown() >= self.line().text.chars().count()
    }

    /// 글자가 나오는 중이면 모두 보여 주고, 다 나왔으면 다음 대사로 넘어간다. 끝났으면 `false`.
    pub fn advance(&mut self) -> bool {
        if !self.typed() {
            self.ticks = self.line().text.chars().count() as u32 * TYPE_TICKS;
            return true;
        }
        self.line += 1;
        self.ticks = 0;
        self.age = 0;
        self.line < self.spoken().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_ends_and_nobody_absent_speaks() {
        let floors = crate::castle::PLACES.into_iter().flat_map(|p| [Scene::Enter(p), Scene::Boss(p), Scene::Won(p)]);
        let scenes = floors.chain([Scene::Start, Scene::Earth, Scene::Shop, Scene::Key, Scene::Exit, Scene::Ending]);
        let folks = crate::castle::PLACES.map(Speaker::Boss).into_iter().chain([Speaker::Keeper, Speaker::Princess]);
        let chats = folks.flat_map(|who| (0..chat::chats(who).len()).map(move |n| Scene::Chat(who, n)));
        let scenes = scenes.chain(chats).chain(crate::castle::PLACES.map(Scene::Favor));
        for scene in scenes.filter(|&s| Talk::any(s, true)) {
            // 대화 상자에는 세 줄까지 들어간다.
            assert!(scene.lines().iter().all(|l| l.text.chars().count() <= 70), "{scene:?}");
            for solo in [false, true] {
                let mut talk = Talk::new(scene, solo);
                let mut presses = 1;
                assert!(talk.line().who != Speaker::Two || !solo);
                while talk.advance() {
                    assert!(talk.line().who != Speaker::Two || !solo);
                    presses += 1;
                }
                // 대사마다 한 번은 글자를 채우고 한 번은 넘긴다.
                assert_eq!(presses, talk.spoken().count() * 2);
            }
        }
    }
}
