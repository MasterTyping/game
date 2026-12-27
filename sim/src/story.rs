//! 시나리오. 대화하는 동안 게임은 멈춘다.

use serde::{Deserialize, Serialize};

use crate::castle::Place;
use crate::{chat, clock, crystal, heart, rooms, throne};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Speaker {
    One,
    Two,
    /// 안뜰 상점의 두더지 모리.
    Keeper,
    /// 원소 도둑.
    Shadow,
    /// 아리 공주. 옥좌에서 싸우는 동안에는 `Boss(Place::Throne)`이다.
    Princess,
    /// 그 층의 보스.
    Boss(Place),
    /// 그 층에서 가게를 여는, 모리의 동기. 정원에는 바람 장수 달래가 있다.
    Peddler(Place),
}

/// 말할 때의 표정. 색상환을 돌듯 감정마다 하나씩이고, 순서는 머그샷의 순서다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Calm,
    Happy,
    Sad,
    Angry,
    /// 수줍거나 민망하다.
    Shy,
    /// 장난스럽거나 비꼰다.
    Sly,
    /// 제정신이 아니다.
    Mad,
    /// 어리둥절하다.
    Lost,
    /// 마음이 놓인다.
    Eased,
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
    /// 예전 저장 파일에만 남아 있다. 정원의 가게를 모리가 보던 때의 인사다.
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
    /// 그 층의 가게 주인을 처음 만났다.
    Meet(Place),
    /// 가게의 놀이에 답했다. 달래의 번호는 `shop::Gale`의 차례이고, 그다음은 맞혔지만 가져갈 물건이 없을 때다. 모리는 두 할, 네 할, 낮은 수이고, 한결은 얕은 값, 깊은 값, 닫힌 덧문이다.
    Deal(Place, usize),
    /// 그 층의 보스를 이긴 뒤에야 가게 주인을 처음 만났다.
    Late(Place),
    /// 앞뜰에서 모리가 하는 부탁: 처음, 아직 덜 찾았을 때, 다 찾아 주었을 때, 그 뒤.
    Quest(usize),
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

pub(crate) const fn blush(who: Speaker, text: &'static str) -> Line {
    Line { who, mood: Mood::Shy, text }
}

pub(crate) const fn tease(who: Speaker, text: &'static str) -> Line {
    Line { who, mood: Mood::Sly, text }
}

pub(crate) const fn rave(who: Speaker, text: &'static str) -> Line {
    Line { who, mood: Mood::Mad, text }
}

pub(crate) const fn wonder(who: Speaker, text: &'static str) -> Line {
    Line { who, mood: Mood::Lost, text }
}

pub(crate) const fn ease(who: Speaker, text: &'static str) -> Line {
    Line { who, mood: Mood::Eased, text }
}

impl Scene {
    /// 이 장면에서 말하는, 플레이어가 아닌 이들.
    pub(crate) fn guests(self) -> impl Iterator<Item = Speaker> {
        self.lines().iter().map(|l| l.who).filter(|who| !matches!(who, Speaker::One | Speaker::Two))
    }

    fn lines(self) -> &'static [Line] {
        use Speaker::*;
        match self {
            Scene::Start => const {
                &[
                    wonder(One, "'큰비 내려와 언덕이 잠길 때...' 밤마다 듣던 노래가 며칠째 끊겼다. 이 성에서 온 편지를 다시 읽자."),
                    say(Princess, "'이 성의 노래지기 아리가 씁니다. 이 방울이 깨지지 않고 닿았기를 바랍니다.'"),
                    say(Princess, "'흙과 바람과 불과 물이 이 성을 떠받칩니다. 그 값으로 삼백 년 동안, 밤마다 노래를 바쳤습니다.'"),
                    cry(Princess, "'두건 쓴 도둑이 원소들을 흩어 놓았습니다. 저는 지금 유리구슬 안에 있습니다.'"),
                    cry(Princess, "'노래가 끊겨 성이 가라앉고 있습니다. 부디 원소들을 찾아 주십시오. 성문은 열려 있습니다.'"),
                    wonder(Two, "편지에 적힌 대로군. 방금도 바닥돌이 한 뼘 내려앉았다."),
                    say(One, "청을 받고 온 길이다. 끊긴 노래가 다시 들리기 전에는 돌아가지 않겠다."),
                    say(One, "바람이 멎어 몸이 무겁고 날개도 펴지지 않는다. 이 뜰 어딘가에 흩어진 바람의 조각을 찾아야겠다."),
                    say(One, "저기 등불 곁에 누가 서 있구나. 먼저 이 성의 사정을 물어보자."),
                ]
            },
            Scene::Earth => const {
                &[
                    wonder(One, "흙의 원소다. 손을 대자 옷까지 바뀌었다. 편지 뒷장에 적혀 있던 그대로구나."),
                    say(Princess, "'추신. 원소는 힘을 빌려 간 이에게 옷을 지어 줍니다. 옛 언약의 표시이니 놀라지 마십시오.'"),
                    tease(Two, "가라앉는 성에서 추신까지 쓰셨군. 급히 쓴 글씨는 한 자도 없다."),
                    say(One, "대롱에서 흙 방울이 나온다. 느리고 묵직하지만, 늘어선 적을 한 번에 뚫는구나."),
                    say(One, "대롱 바꾸기를 누르고 있으면 고리가 열린다. 그대로 좌우로 움직여 고르자."),
                ]
            },
            Scene::Shop => &[],
            Scene::Quest(0) => const {
                &[
                    wonder(Keeper, "누구인가? ...도둑은 아니로군. 도둑은 발소리를 내지 않더군."),
                    say(One, "편지를 받고 왔습니다. 성에 노래가 끊겼다고 들었습니다."),
                    cry(Keeper, "바람이 멎던 밤에 화분이 다 넘어졌네. 노래꽃 씨앗 세 알이 굴러가 버렸어."),
                    say(Keeper, "한 알은 회랑, 한 알은 과수원, 한 알은 가시 폐허일세. 내 다리로는 정령들 사이를 못 지나네."),
                    say(One, "찾아오겠습니다. 어차피 그 길로 가야 합니다."),
                    say(Keeper, "정령이 땅을 긁으면 옆으로 비키게. 덮치고 나면 숨이 차서 한참을 서 있네. 그때 방울을 불게."),
                    say(Keeper, "닫힌 문의 열쇠는 우두머리가 지키는 궤에 있네. 궤 앞에서는 특수 버튼을 누르게."),
                ]
            },
            Scene::Quest(1) => const {
                &[
                    say(Keeper, "회랑, 과수원, 가시 폐허. 한 알씩일세. 푸르게 빛나니 어두운 구석을 보게."),
                ]
            },
            Scene::Quest(2) => const {
                &[
                    smile(Keeper, "세 알 모두 성하군! 봄이 오면 이 담 밑에서 첫 줄이 다시 들리겠어."),
                    say(Keeper, "이 외투를 가져가게. 옛 정원지기가 가시밭에서 입던 것일세. 웬만한 발톱은 미끄러지네."),
                    tease(Two, "두더지 어른께는 소매가 길었겠습니다."),
                    blush(Keeper, "...세 번 접어도 땅에 끌리더군."),
                ]
            },
            Scene::Quest(_) => const {
                &[
                    ease(Keeper, "씨앗은 볕이 드는 담 밑에 묻었네. 나는 안뜰에 먼저 가 있겠네. 등불을 켜 두지."),
                ]
            },
            Scene::Key => const {
                &[
                    smile(One, "반쪽 둘이 맞물려 열쇠가 되었구나. 이것으로 위로 가는 문을 열 수 있겠다."),
                    wonder(Shadow, "거기서 방울을 부는 자, 누구냐?"),
                    tease(Two, "도둑이 먼저 누구냐고 묻는군."),
                    shout(One, "원소를 훔친 것이 너로구나. 공주님은 어디 계시지?"),
                    blush(Shadow, "말할 수 없다."),
                    tease(One, "모른다는 말은 아니구나."),
                    shout(Shadow, "원소도 노래도 이제 내 것이다. 돌아가라!"),
                    say(One, "그럴 수 없다. 성이 가라앉고 있다."),
                    blush(Shadow, "...그럼 올라와 보든가."),
                ]
            },
            Scene::Boss(Place::Garden) => const {
                &[
                    tease(Boss(Place::Garden), "길손이로구나. 둘러보는 것은 좋다만 말리지는 마라. 이 바람은 두건 쓴 이가 내게 맡겼다."),
                    tease(Two, "훔친 것을 맡아 두셨군요."),
                    say(One, "그 바람이 없어 성이 가라앉고 있습니다. 돌려주십시오."),
                    cry(Boss(Place::Garden), "삼백 년 동안 이 성의 창을 두드렸다. 그런데도 내 이름을 묻는 이는 하나 없더구나."),
                    say(One, "그렇다면 지금 묻겠습니다. 이름이 무엇입니까?"),
                    rave(Boss(Place::Garden), "팔랑이다. 회오리가 되고 나서야 이름을 묻는구나. 그러니 이 바람은 돌려줄 수 없다!"),
                    shout(One, "온다! 바닥을 훑는 바람은 뛰어넘고, 그림자가 지면 비켜!"),
                ]
            },
            Scene::Won(Place::Garden) => const {
                &[
                    cry(Boss(Place::Garden), "내가 졌구나. 폭풍이 되면 모두 나를 볼 줄 알았다. 그런데 사람들은 창문부터 닫더구나."),
                    say(One, "그 바람개비도 두건 쓴 이가 주었습니까?"),
                    wonder(Boss(Place::Garden), "아니다. 바람개비는 두건 쓴 이보다 먼저 왔다. 이름은 없고, 자루에 오래 쥔 손때만 남아 있더구나."),
                    ease(Boss(Place::Garden), "돌려 보니 바람이 내 말을 들었다. 이제 그 바람을 데려가거라."),
                    say(Boss(Place::Garden), "떠나기 전에 옛 언약 하나를 들어라. 바람은 문을 잠근 집에 머물지 않는다."),
                    ease(One, "기억하겠습니다. 바람이 옷을 지어 주었군요. 바람의 대롱이면 길을 막은 먹구름도 날려 버릴 수 있겠습니다."),
                    cry(Princess, "...들리십니까...? 아리입니다... 발소리가... 가까워졌습니다..."),
                    blush(Two, "발소리가 거기까지 들리는군. 이제 와서 살살 걸을 수도 없다."),
                    say(One, "바람에 실려 온 목소리라 자꾸 끊기는구나. 원소를 더 찾으면 또렷이 들리겠다."),
                ]
            },
            Scene::Enter(Place::Hub) => const {
                &[
                    ease(Keeper, "바람이 돌아왔더군. 고맙네. 여기는 성의 안뜰, 내가 돌보는 곳일세."),
                    say(Keeper, "첫 노래지기 벼리가 네 원소와 언약을 맺었네. 밤마다 노래하겠다고 맹세했지."),
                    cry(Keeper, "그 맹세가 삼백 년을 이어 왔네. 며칠 전 밤에도 문간에 앉아 기다렸는데, 노래가 오지 않더군."),
                    say(One, "끊긴 노래를 다시 잇고 싶습니다. 남은 원소는 어디에 있습니까?"),
                    say(Keeper, "불은 태엽 탑에, 물은 수정 온실에 있네. 어느 쪽을 먼저 가도 되네."),
                    say(One, "도둑은 어디에 있습니까?"),
                    say(Keeper, "성 꼭대기에 있네. 그 문은 바람과 불과 물이 모두 모여야 열리네."),
                    say(Keeper, "대롱 바꾸기를 누르고 있으면 고리가 열리네. 그대로 좌우로 움직여 대롱을 고르게. 옷도 함께 바뀌네."),
                    say(One, "문을 두드리면 되는군요. 다녀오겠습니다."),
                    cry(Keeper, "그 말을 하고 돌아오지 않은 이가 많았네. ...등불을 켜 두지."),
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
            Scene::Meet(place) => chat::meet(place),
            Scene::Deal(place, n) => chat::deal(place, n),
            Scene::Late(place) => chat::late(place),
            Scene::Exit => const {
                &[
                    say(One, "성 안쪽에서 톱니 도는 소리가 들리는구나."),
                    say(Two, "발밑의 돌은 아직도 내려앉고 있다."),
                    say(One, "바람 하나로는 이 성을 떠받치지 못한다. 불과 물도 저 안에 있겠구나. 들어가자."),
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
        let folks = crate::castle::PLACES.map(Speaker::Boss).into_iter().chain([Speaker::Keeper, Speaker::Princess, Speaker::Peddler(Place::Garden), Speaker::Peddler(Place::Clock), Speaker::Peddler(Place::Crystal), Speaker::Peddler(Place::Heart), Speaker::Peddler(Place::Throne)]);
        let chats = folks.flat_map(|who| (0..chat::chats(who).len()).map(move |n| Scene::Chat(who, n)));
        let scenes = scenes.chain(chats).chain(crate::castle::PLACES.map(Scene::Favor)).chain((0..4).map(Scene::Quest)).chain([Scene::Meet(Place::Garden), Scene::Late(Place::Garden)]).chain((0..5).map(|n| Scene::Deal(Place::Garden, n))).chain([Scene::Meet(Place::Hub), Scene::Meet(Place::Clock), Scene::Late(Place::Clock)]).chain((0..3).flat_map(|n| [Scene::Deal(Place::Hub, n), Scene::Deal(Place::Clock, n)])).chain([Place::Crystal, Place::Heart].into_iter().flat_map(|p| [Scene::Meet(p), Scene::Late(p)].into_iter().chain((0..6).map(move |n| Scene::Deal(p, n))))).chain([Scene::Meet(Place::Throne), Scene::Late(Place::Throne)]).chain((0..12).map(|n| Scene::Deal(Place::Throne, n)));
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
