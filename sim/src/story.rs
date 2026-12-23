//! 시나리오. 대화하는 동안 게임은 멈춘다.

use serde::{Deserialize, Serialize};

use crate::castle::Place;
use crate::{clock, crystal, heart};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Speaker {
    One,
    Two,
    /// 정원 상점의 두더지.
    Keeper,
    /// 원소 도둑.
    Shadow,
    /// 성 꼭대기에 갇힌 아리 공주.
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
                    smile(One, "비눗방울을 타고 오니 정말 구름 위의 성이야! 편지를 다시 읽어 보자."),
                    say(Princess, "내 비눗방울을 잡아 줘서 고마워. 나는 이 성에 사는 아리 공주야."),
                    say(Princess, "흙, 바람, 불, 물에게 노래를 불러 성을 띄우고 계절을 돌리는 게 내 일이지."),
                    cry(Princess, "그런데 두건 쓴 도둑이 원소들을 훔쳐 흩어 놓고, 나를 유리구슬에 가뒀어."),
                    cry(Princess, "성이 조금씩 가라앉고 있어. 부탁이야, 원소들을 찾아 줘!"),
                    say(Two, "앗, 방금 덜컹했어! 바람이 멎어서 새가 되어도 높이는 못 날겠는걸."),
                    say(One, "공주님은 어디에 갇혀 있을까? 위로 가는 문은 잠겼을 테니 열쇠부터 찾자."),
                    smile(One, "저 반짝이는 벽 좀 봐! 비눗방울을 불어 볼까?"),
                ]
            },
            Scene::Earth => const {
                &[
                    smile(One, "흙의 원소다! 빛이 몸을 감싸더니 흙의 옷이 됐어. 편지 끝에 뭐라고 쓰여 있더라?"),
                    say(Princess, "추신. 원소는 마음이 맞는 친구에게 옷을 지어 준단다. 잘 어울릴 거야!"),
                    say(Two, "대롱도 흙의 대롱이 됐네. 이제 흙 방울이 나오나 봐."),
                    say(One, "흙 방울은 느려도 묵직해서, 늘어선 적을 한 번에 뚫고 가겠다."),
                    smile(One, "대롱 바꾸기를 누르고 있으면 고리가 열려. 그대로 좌우로 움직여 골라 보자!"),
                ]
            },
            Scene::Shop => const {
                &[
                    say(Keeper, "아이고, 깜짝이야! 벽을 뚫고 들어온 손님은 처음이네."),
                    cry(Keeper, "나는 정원을 돌보는 두더지 모리야. 원소들이 사라지고는 손님이 뚝 끊겼지."),
                    say(One, "아리 공주를 구하러 왔어. 도둑은 어떻게 생겼어?"),
                    say(Keeper, "두건 쓴 그림자밖에 못 봤단다. 공주님이 노래하는 밤마다 창밖을 맴돌던걸."),
                    say(Keeper, "흙은 무거워서 멀리 못 가고 앞뜰에 쿵 떨어졌단다. 선반 위는 살펴봤니?"),
                    smile(Keeper, "숨은 것이 궁금하면 돋보기, 높이 뛰고 싶으면 장화를 사 가. 새 대롱도 있단다!"),
                ]
            },
            Scene::Key => const {
                &[
                    smile(One, "열쇠다! 이제 위층으로 갈 수 있어."),
                    say(Shadow, "...누가 정원에서 방울을 부는 거지?"),
                    say(Two, "방금 그 목소리, 들었어?"),
                    shout(One, "원소 도둑이구나! 아리 공주를 돌려줘!"),
                    shout(Shadow, "올라올 테면 올라와 봐. 원소도 노래도 이제 다 내 거야."),
                ]
            },
            Scene::Boss(Place::Garden) => const {
                &[
                    say(Boss(Place::Garden), "팔랑, 팔랑! 도둑님이 나한테 바람을 맡겼어. 이제 온종일 빙글빙글 돌 거야!"),
                    say(Two, "허수아비가 말을 해! 바람을 혼자 다 쓰고 있었구나."),
                    say(One, "바닥을 훑는 바람은 뛰어서 넘고, 그림자가 보이면 비켜!"),
                ]
            },
            Scene::Won(Place::Garden) => const {
                &[
                    smile(Boss(Place::Garden), "아이고 어지러워... 졌다, 졌어. 바람은 돌려줄게. 혼자 도는 것도 심심했거든."),
                    smile(One, "바람이 몸을 감싸더니 새 옷이 됐어! 바람의 대롱이면 먹구름도 날려 버리겠다."),
                    cry(Princess, "...들... 려? 나... 아리... 고마... 워..."),
                    smile(Two, "공주님 목소리야! 바람이 실어다 주나 봐."),
                    say(One, "아직 드문드문 들려. 원소를 더 찾으면 또렷해질 거야!"),
                ]
            },
            Scene::Enter(Place::Hub) => const {
                &[
                    smile(Keeper, "정원에 바람이 다시 불어! 나, 두더지 모리가 고맙다고 절하마. 여기는 성의 안뜰이야."),
                    say(Keeper, "불은 태엽 탑에, 물은 수정 온실에 있단다. 어디든 먼저 가도 돼."),
                    say(Keeper, "꼭대기 문은 바람, 불, 물을 모두 되찾아야 열린단다. 도둑이 그리로 올라가더구나."),
                    smile(Keeper, "대롱 바꾸기를 누른 채 좌우로 고르면 옷도 따라 바뀐단다. 멋쟁이가 따로 없지!"),
                    say(One, "문 앞에서 특수 동작을 누르면 되지? 다녀올게!"),
                ]
            },
            Scene::Enter(place) => match place {
                Place::Clock => clock::ENTER,
                Place::Crystal => crystal::ENTER,
                Place::Heart => heart::ENTER,
                _ => &[],
            },
            Scene::Boss(place) => match place {
                Place::Clock => clock::BOSS,
                Place::Crystal => crystal::BOSS,
                Place::Heart => heart::BOSS,
                _ => &[],
            },
            Scene::Won(place) => match place {
                Place::Clock => clock::WON,
                Place::Crystal => crystal::WON,
                Place::Heart => heart::WON,
                _ => &[],
            },
            Scene::Ending => heart::ENDING,
            Scene::Exit => const {
                &[
                    say(One, "성 안쪽에서 톱니바퀴 도는 소리가 들려."),
                    say(Two, "바닥이 또 덜컹했어. 바람만으로는 성을 띄우기 힘든가 봐."),
                    smile(One, "불과 물도 저 안에 있을 거야. 가자, 공주님이 기다려!"),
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
    /// 혼자면 2P의 대사를 건너뛴다.
    solo: bool,
}

impl Talk {
    pub fn new(scene: Scene, solo: bool) -> Self {
        let dressing = matches!(scene, Scene::Earth | Scene::Won(Place::Garden | Place::Clock | Place::Crystal));
        Self { scene, line: 0, wait: if dressing { DRESS_TICKS } else { 0 }, ticks: 0, solo }
    }

    /// 할 말이 있는 장면인지.
    pub(crate) fn any(scene: Scene, solo: bool) -> bool {
        Talk::new(scene, solo).spoken().next().is_some()
    }

    pub fn line(&self) -> &'static Line {
        self.spoken().nth(self.line).expect("대사가 남아 있을 때만 대화 중이다")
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
