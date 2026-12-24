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
                    say(One, "구름 위에 진짜 성이 있었네. 편지, 다시 한번 읽어 볼게."),
                    say(Princess, "'이 비눗방울이 누군가에게 닿았다면 다행입니다. 저는 이 성에 사는 아리라고 합니다.'"),
                    say(Princess, "'흙, 바람, 불, 물에게 노래를 불러 성을 띄우고 계절을 돌리는 것이 제 일이었습니다.'"),
                    cry(Princess, "'얼마 전 두건을 쓴 도둑이 원소들을 훔쳐 흩어 놓고, 저를 유리구슬에 가뒀습니다.'"),
                    cry(Princess, "'성이 가라앉고 있습니다. 염치없지만 부탁드립니다. 원소들을 찾아 주세요.'"),
                    say(Two, "방금 바닥이 흔들렸어. 편지에 적힌 그대로야. 바람이 멎어서 날개도 안 펴지고."),
                    say(One, "몸도 무거워. 저 둥근 문 너머의 종을 울리면 바람이 조금은 돌아온대."),
                    say(One, "잠깐, 저 벽만 빛이 달라. 비눗방울을 한번 불어 볼까."),
                ]
            },
            Scene::Earth => const {
                &[
                    say(One, "흙의 원소야. 손만 댔는데 옷까지 바뀌었어. 편지 뒷장에 뭐가 더 있었는데."),
                    say(Princess, "'추신. 원소는 마음에 든 사람에게 옷을 지어 줍니다. 놀라지 않으셨으면 좋겠네요.'"),
                    say(Two, "벌써 놀랐는데. 갇힌 사람치고는 준비성이 좋네. 그보다 대롱도 달라졌어."),
                    say(One, "흙 방울이 나와. 느리지만 묵직해서, 늘어선 적을 한 번에 뚫겠어."),
                    say(One, "대롱 바꾸기를 누르고 있으면 고리가 열려. 그대로 좌우로 움직여서 고르면 돼."),
                ]
            },
            Scene::Shop => const {
                &[
                    say(Keeper, "문도 아니고 벽으로 들어온 손님은 처음이군."),
                    say(One, "죄송해요. 벽 빛깔이 다르길래... 여기는 뭐 하는 곳이에요?"),
                    say(Keeper, "가게지. 나는 모리. 정원을 돌보는 두더지라네. 원소가 사라진 뒤로는 손님도 끊겼고."),
                    say(One, "아리 공주님을 찾고 있어요. 혹시 도둑을 보셨어요?"),
                    say(Keeper, "두건 쓴 그림자만 봤네. 공주님이 노래하는 밤마다 창밖에 서 있더군."),
                    say(One, "그런데 안 쫓아내셨어요?"),
                    say(Keeper, "듣기만 하다 가는데 무슨 수로 쫓아내나. ...그때 말이라도 걸어 볼 걸 그랬지."),
                    say(Keeper, "흙은 무거워서 멀리 못 갔지. 나선 나무 쪽에서 떨어지는 소리가 났는데, 위까지 올라가 봤나?"),
                    smile(Keeper, "숨은 것을 보려면 돋보기, 높이 뛰려면 장화. 새 대롱도 있네. 외상은 안 되고."),
                ]
            },
            Scene::Key => const {
                &[
                    smile(One, "반쪽 둘이 맞물렸어. 위로 가는 문의 열쇠야."),
                    say(Shadow, "누구야. 정원에서 방울 부는 거."),
                    say(Two, "방금 그 목소리, 들었지?"),
                    shout(One, "네가 원소를 훔쳤구나. 공주님은 어디 있어?"),
                    say(Shadow, "말 못 해. 원소도 노래도 이제 내 거야. 돌아가."),
                    say(One, "안 돌아가면?"),
                    shout(Shadow, "...그럼 올라와 보든가."),
                ]
            },
            Scene::Boss(Place::Garden) => const {
                &[
                    smile(Boss(Place::Garden), "손님이네. 구경은 해도 되는데 말리지는 마. 도둑님이 이 바람, 나한테 맡겼거든."),
                    say(Two, "허수아비가 말을 하네."),
                    say(One, "돌려줘. 그 바람이 없어서 성이 가라앉고 있어."),
                    shout(Boss(Place::Garden), "싫어. 평생 한자리에 서 있었다고. 이제 겨우 돌 수 있게 됐는데!"),
                    say(One, "온다. 바닥을 훑는 바람은 뛰어넘고, 그림자가 지면 비켜!"),
                ]
            },
            Scene::Won(Place::Garden) => const {
                &[
                    cry(Boss(Place::Garden), "...졌네. 나는 멈췄는데 세상은 아직도 돌아."),
                    say(One, "괜찮아?"),
                    smile(Boss(Place::Garden), "응. 바람은 가져가. 바람개비는 선물이라 안 되고. ...혼자 도는 거, 금방 심심해지더라."),
                    smile(One, "바람의 옷이야. 이 대롱이면 먹구름도 날려 버리겠어."),
                    cry(Princess, "...들려요...? 저... 아리... 고마..."),
                    smile(Two, "공주님 목소리야. 바람에 실려 왔나 봐."),
                    say(One, "자꾸 끊겨. 원소를 더 찾으면 제대로 들릴 거야."),
                ]
            },
            Scene::Enter(Place::Hub) => const {
                &[
                    smile(Keeper, "바람이 돌아왔더군. 고맙네. 정원을 돌보는 두더지 모리일세. 여기는 성의 안뜰이고."),
                    say(One, "남은 원소는 어디 있어요?"),
                    say(Keeper, "불은 태엽 탑, 물은 수정 온실. 어느 쪽을 먼저 가도 되네."),
                    say(One, "도둑은요?"),
                    say(Keeper, "꼭대기로 올라갔네. 그 문은 바람, 불, 물이 다 모여야 열리지."),
                    say(Keeper, "대롱 바꾸기를 누른 채 좌우로 고르면 옷도 따라 바뀌네. 급하다고 잊지 말게."),
                    smile(One, "문 앞에서 특수 동작을 누르면 되죠? 다녀올게요."),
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
                    say(Two, "바닥도 아직 흔들려. 바람 하나로는 모자란가 봐."),
                    say(One, "불하고 물도 저 안에 있을 거야. 가자. 기다리는 사람이 있어."),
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
