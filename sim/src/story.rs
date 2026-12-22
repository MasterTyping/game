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
    /// 바람 도둑.
    Shadow,
    /// 그 층의 보스.
    Boss(Place),
}

pub struct Line {
    pub who: Speaker,
    pub happy: bool,
    pub text: &'static str,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Scene {
    Start,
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

pub(crate) const fn say(who: Speaker, text: &'static str) -> Line {
    Line { who, happy: false, text }
}

pub(crate) const fn smile(who: Speaker, text: &'static str) -> Line {
    Line { who, happy: true, text }
}

impl Scene {
    fn lines(self) -> &'static [Line] {
        use Speaker::*;
        match self {
            Scene::Start => const {
                &[
                    say(One, "여기가 구름 위의 성이구나. 그런데 이상해. 정원에 바람이 한 점도 없어."),
                    say(Two, "바람이 없으면 나는 새가 되어도 높이 못 날아. 누가 바람을 훔쳐 간 걸까?"),
                    say(Two, "위로 가는 문은 잠겨 있을 거야. 열쇠부터 찾자."),
                    smile(One, "저 반짝이는 벽 좀 봐! 비눗방울을 불어 볼까?"),
                ]
            },
            Scene::Shop => const {
                &[
                    say(Keeper, "아이고, 깜짝이야! 벽을 뚫고 들어온 손님은 처음이네."),
                    say(Keeper, "나는 모리. 이 정원을 돌보는 두더지야. 바람이 멎고 나서는 손님이 뚝 끊겼지."),
                    say(One, "바람은 누가 가져갔어?"),
                    say(Keeper, "바람 도둑이지. 성 꼭대기에 산다는데, 나는 그림자밖에 못 봤어."),
                    smile(Keeper, "숨은 것이 궁금하면 돋보기, 높이 뛰고 싶으면 장화를 사 가. 새 대롱도 있단다!"),
                ]
            },
            Scene::Key => const {
                &[
                    smile(One, "열쇠다! 이제 위층으로 갈 수 있어."),
                    say(Shadow, "...누가 내 정원에서 방울을 부는 거지?"),
                    say(Two, "방금 그 목소리, 들었어?"),
                    say(Shadow, "올라올 테면 올라와 봐. 바람은 이미 내 것이니까."),
                ]
            },
            Scene::Boss(Place::Garden) => const {
                &[
                    say(Boss(Place::Garden), "팔랑, 팔랑! 바람은 다 내 거야. 도둑님이 남은 바람을 나한테 줬거든!"),
                    say(Two, "허수아비가 말을 해!"),
                    say(One, "바닥을 훑는 바람은 뛰어서 넘고, 그림자가 보이면 비켜!"),
                ]
            },
            Scene::Won(Place::Garden) => const {
                &[
                    smile(Boss(Place::Garden), "아이고 어지러워... 졌다, 졌어. 이 바람은 돌려줄게."),
                    smile(One, "돌풍 대롱을 얻었다! 먹구름도 날려 버릴 수 있겠어."),
                ]
            },
            Scene::Enter(Place::Hub) => const {
                &[
                    smile(Keeper, "정원에 바람이 다시 불어! 고맙다, 고마워. 여기는 성의 안뜰이야."),
                    say(Keeper, "태엽 탑과 수정 온실은 아무 데나 먼저 가도 돼. 꼭대기 문은 세 바람을 모두 찾아야 열린단다."),
                    say(One, "문 앞에서 특수 동작을 누르면 되지?"),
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
                    say(Two, "도둑은 더 위에 있을 거야. 나머지 바람도 저 안에 있겠지."),
                    smile(One, "가자. 바람을 되찾으러!"),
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
    pub ticks: u32,
    /// 혼자면 2P의 대사를 건너뛴다.
    solo: bool,
}

impl Talk {
    pub fn new(scene: Scene, solo: bool) -> Self {
        Self { scene, line: 0, ticks: 0, solo }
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
        let scenes = floors.chain([Scene::Start, Scene::Shop, Scene::Key, Scene::Exit, Scene::Ending]);
        for scene in scenes.filter(|&s| Talk::any(s, true)) {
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
