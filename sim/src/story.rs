//! 시나리오. 대화하는 동안 게임은 멈춘다.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Speaker {
    One,
    Two,
    /// 정원 상점의 두더지.
    Keeper,
    /// 바람 도둑.
    Shadow,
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
}

/// 글자 하나가 나타나는 틱.
const TYPE_TICKS: u32 = 2;

const fn say(who: Speaker, text: &'static str) -> Line {
    Line { who, happy: false, text }
}

const fn smile(who: Speaker, text: &'static str) -> Line {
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
                    say(Keeper, "바람 도둑이지. 성꼭대기에 산다는데, 나는 그림자밖에 못 봤어."),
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
            Scene::Exit => const {
                &[
                    say(One, "위에서 톱니바퀴 도는 소리가 들려."),
                    say(Two, "태엽 탑이야. 도둑도 저기로 올라갔을 거야."),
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
        for scene in [Scene::Start, Scene::Shop, Scene::Key, Scene::Exit] {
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
