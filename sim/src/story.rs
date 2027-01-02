//! 시나리오. 대화하는 동안 게임은 멈춘다.

use serde::{Deserialize, Serialize};

use crate::castle::Place;
use crate::{chat, clock, crystal, glass, heart, keep, rooms, steeple, summit, tale, throne};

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
    /// 두 사람을 깨운, 품삯을 셈하는 사람.
    Seogi,
    /// 문지기. 이름은 4층에서 밝힌다.
    Gatekeeper,
    /// 옛 성의 석공. 싸우는 동안에도 이 이름으로 말한다.
    Greng,
    /// 등지기. 등에서 나오는 목소리도, 첨탑에서 싸우는 동안에도 이 이름이다.
    Byeotnwi,
    /// 허리의 등에서 나오는 목소리. 몸이 없다.
    Lamp,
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

#[derive(Debug)]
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
    /// 새 층의 길에서 눈에 띈 것과 그 번호.
    Sight(Place, usize),
    /// 옛 성의 지하실에서 듣는 이야기의 토막. 이름과 등의 주인을 이것으로 되살린다(`World::named`, `World::swapped`).
    Cellar(u8),
    /// 4층을 이기고 돌아온 마당의 밥상.
    Supper,
    /// 꼭대기의 두 줄 앞에서 서로에게 하는 부탁. 둘일 때, 혼자 1P일 때, 혼자 2P일 때의 번호다.
    Ask(u8),
}

/// 글자 하나가 나타나는 틱.
const TYPE_TICKS: u32 = 2;
/// 새 원소의 옷을 갈아입는 모습이 대화 상자에 가리지 않게 기다리는 틱.
const DRESS_TICKS: u32 = 100;
/// 진 보스가 무너지는 모습을 다른 장면보다 먼저 보여 주는 틱.
pub const FALL: u32 = 80;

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
    /// 혼자여도 짝이 등의 그림자로 나와 말하는지. 새 층의 대사는 둘의 것 한 벌뿐이다.
    pub fn both(self) -> bool {
        matches!(self, Scene::Enter(Place::Roof) | Scene::Boss(Place::Roof) | Scene::Won(Place::Roof) | Scene::Enter(Place::Keep) | Scene::Boss(Place::Keep) | Scene::Won(Place::Keep) | Scene::Enter(Place::Steeple) | Scene::Boss(Place::Steeple) | Scene::Won(Place::Steeple) | Scene::Enter(Place::Summit) | Scene::Ask(_) | Scene::Cellar(_) | Scene::Supper | Scene::Boss(Place::Belfry | Place::Glass) | Scene::Won(Place::Belfry | Place::Glass) | Scene::Enter(Place::Glass) | Scene::Sight(..) | Scene::Chat(Speaker::Boss(Place::Roof | Place::Belfry), _) | Scene::Chat(Speaker::Boss(Place::Crystal), chat::GUEST..))
    }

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
                    say(One, "바람이 멎어 몸이 무겁고 날개도 펴지지 않는다. 저 문 너머의 종을 울리면 바람이 조금 돌아온다는구나."),
                    say(One, "그 전에 저 벽을 보자. 저곳만 빛이 다르다. 검기나 마법을 날려 보자."),
                ]
            },
            Scene::Earth => const {
                &[
                    wonder(One, "흙의 원소다. 손을 대자 옷까지 바뀌었다. 편지 뒷장에 적혀 있던 그대로구나."),
                    say(Princess, "'추신. 원소는 힘을 빌려 간 이에게 옷을 지어 줍니다. 옛 언약의 표시이니 놀라지 마십시오.'"),
                    tease(Two, "가라앉는 성에서 추신까지 쓰셨군. 급히 쓴 글씨는 한 자도 없다."),
                    say(One, "무기에 흙의 힘이 실렸다. 느리고 묵직하지만, 늘어선 적을 한 번에 뚫는구나."),
                    say(One, "무기 바꾸기를 누르고 있으면 고리가 열린다. 그대로 좌우로 움직여 고르자."),
                ]
            },
            Scene::Shop => &[],
            Scene::Key => const {
                &[
                    smile(One, "반쪽 둘이 맞물려 열쇠가 되었구나. 이것으로 위로 가는 문을 열 수 있겠다."),
                    wonder(Shadow, "거기서 소란을 피우는 자, 누구냐?"),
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
                    ease(One, "기억하겠습니다. 바람이 옷을 지어 주었군요. 바람의 룬이라면 길을 막은 먹구름도 날려 버릴 수 있겠습니다."),
                    cry(Princess, "...들리십니까...? 아리입니다... 발소리가... 가까워졌습니다..."),
                    blush(Two, "발소리가 거기까지 들리는군. 이제 와서 살살 걸을 수도 없다."),
                    say(One, "바람에 실려 온 목소리라 자꾸 끊기는구나. 원소를 더 찾으면 또렷이 들리겠다."),
                ]
            },
            Scene::Enter(Place::Hub) => const {
                &[
                    ease(Keeper, "바람이 돌아왔더군. 고맙네. 나는 정원지기 모리, 여기는 성의 안뜰일세."),
                    say(Keeper, "첫 노래지기 벼리가 네 원소와 언약을 맺었네. 밤마다 노래하겠다고 맹세했지."),
                    cry(Keeper, "그 맹세가 삼백 년을 이어 왔네. 며칠 전 밤에도 문간에 앉아 기다렸는데, 노래가 오지 않더군."),
                    say(One, "끊긴 노래를 다시 잇고 싶습니다. 남은 원소는 어디에 있습니까?"),
                    say(Keeper, "불은 태엽 탑에, 물은 수정 온실에 있네. 어느 쪽을 먼저 가도 되네."),
                    say(One, "도둑은 어디에 있습니까?"),
                    say(Keeper, "성 꼭대기에 있네. 그 문은 바람과 불과 물이 모두 모여야 열리네."),
                    say(Keeper, "무기 바꾸기를 누르고 있으면 고리가 열리네. 그대로 좌우로 움직여 무기를 고르게. 옷도 함께 바뀌네."),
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
                Place::Roof => tale::ENTER,
                Place::Glass => glass::tale::ENTER,
                Place::Keep => keep::tale::ENTER,
                Place::Steeple => steeple::tale::ENTER,
                Place::Summit => summit::tale::ENTER,
                _ => &[],
            },
            Scene::Boss(place) => match place {
                Place::Clock => clock::BOSS,
                Place::Crystal => crystal::BOSS,
                Place::Heart => heart::BOSS,
                Place::Throne => throne::BOSS,
                Place::Roof => tale::BOSS,
                Place::Belfry => tale::COUNT,
                Place::Glass => glass::tale::BOSS,
                Place::Keep => keep::tale::BOSS,
                Place::Steeple => steeple::tale::BOSS,
                _ => &[],
            },
            Scene::Won(place) => match place {
                Place::Clock => clock::WON,
                Place::Crystal => crystal::WON,
                Place::Heart => heart::WON,
                Place::Throne => throne::WON,
                Place::Roof => tale::WON,
                Place::Belfry => tale::TALLY,
                Place::Glass => glass::tale::WON,
                Place::Keep => keep::tale::WON,
                Place::Steeple => steeple::tale::WON,
                _ => &[],
            },
            Scene::Ending => throne::ENDING,
            Scene::Chat(who, n) => chat::chats(who)[n].lines,
            Scene::Favor(place) => chat::favor(place),
            Scene::Meet(place) => chat::meet(place),
            Scene::Deal(place, n) => chat::deal(place, n),
            Scene::Late(place) => chat::late(place),
            Scene::Sight(Place::Belfry, _) => tale::BEDS,
            Scene::Sight(Place::Glass, n) => glass::tale::SIGHTS[n],
            Scene::Sight(Place::Keep, n) => keep::tale::SIGHTS[n],
            Scene::Sight(Place::Steeple, n) => steeple::tale::SIGHTS[n],
            Scene::Sight(Place::Summit, n) => summit::tale::SIGHTS[n],
            Scene::Ask(n) => summit::tale::ASKS[n as usize],
            Scene::Sight(_, n) => tale::SIGHTS[n],
            Scene::Cellar(n) => keep::tale::CELLARS[n as usize],
            Scene::Supper => keep::supper::SUPPER,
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
    /// 혼자면 2P의 대사를 건너뛴다. 둘 다 말하는 장면(`Scene::both`)에서는 늘 꺼져 있다.
    solo: bool,
    /// 정말 혼자인지. 둘 다 말하는 장면에도 사람 수에 따라 갈리는 말이 있다.
    alone: bool,
    /// 저마다의 단추를 따로 받는 대사에서 누른 사람.
    gave: [bool; 2],
}

impl Talk {
    pub fn new(scene: Scene, solo: bool) -> Self {
        let fall = if matches!(scene, Scene::Won(_)) { FALL } else { 0 };
        Self { scene, line: 0, wait: fall + Self::dress(scene) + Self::glance(scene, 0), ticks: 0, age: 0, solo: solo && !scene.both(), alone: solo, gave: [false; 2] }
    }

    /// 갈아입는 모습을 비추는 틱.
    fn dress(scene: Scene) -> u32 {
        if matches!(scene, Scene::Earth | Scene::Won(Place::Garden | Place::Clock | Place::Crystal)) { DRESS_TICKS } else { 0 }
    }

    /// 진 보스를 비추는 동안이면 쓰러진 뒤의 틱.
    pub(crate) fn fallen(&self) -> Option<u32> {
        let left = if self.opening() && matches!(self.scene, Scene::Won(_)) { self.wait } else { 0 }.checked_sub(Self::dress(self.scene)).filter(|&left| left > 0)?;
        Some(FALL - left)
    }

    /// 몇째 대사인지.
    pub fn at(&self) -> usize {
        self.line
    }

    /// 아직 첫 대사인지.
    pub(crate) fn opening(&self) -> bool {
        self.line == 0
    }

    /// 말이 다 끝나고 남은 침묵을 비추는 중인지.
    pub fn over(&self) -> bool {
        self.line >= self.spoken().count()
    }

    /// 너새가 말을 끊은 뒤 흐른 틱. 마지막 한마디를 하는 동안에도 이어서 센다.
    pub fn hush(&self) -> Option<u32> {
        (self.scene == Scene::Won(Place::Roof) && self.line == tale::HUSH).then(|| tale::BEAT - self.wait + self.age)
    }

    /// 말을 마친 너새가 날아오르는 것을 배웅하는 중이면 그 틱.
    pub fn leaving(&self) -> Option<u32> {
        (self.scene == Scene::Won(Place::Roof) && self.over()).then(|| tale::LEAVE.checked_sub(self.wait)).flatten()
    }

    /// 할 말이 있는 장면인지.
    pub(crate) fn any(scene: Scene, solo: bool) -> bool {
        Talk::new(scene, solo).spoken().next().is_some()
    }

    pub fn line(&self) -> &'static Line {
        // 말이 끝난 뒤의 침묵에서는 마지막 말이다.
        self.spoken().take(self.line + 1).last().expect("할 말이 있을 때만 대화 중이다")
    }

    /// 말하는 이가 이 장면에서 바로 전에 지은 표정. 처음 말하면 `Calm`이다.
    pub fn before(&self) -> Mood {
        let who = self.line().who;
        self.spoken().take(self.line).filter(|l| l.who == who).last().map_or(Mood::Calm, |l| l.mood)
    }

    fn spoken(&self) -> impl Iterator<Item = &'static Line> + use<> {
        let (scene, solo, alone) = (self.scene, self.solo, self.alone);
        scene.lines().iter().enumerate().filter(move |(n, l)| (!solo || l.who != Speaker::Two) && keep::tale::fits(scene, *n, alone)).map(|l| l.1)
    }

    /// 지금까지 나타난 글자 수.
    pub fn shown(&self) -> usize {
        (self.ticks / TYPE_TICKS) as usize
    }

    pub fn typed(&self) -> bool {
        self.shown() >= self.line().text.chars().count()
    }

    /// 눈에 띈 것을 두고 하는 말이면 그것을 말없이 먼저 보는 틱. 말이 나오면 말하는 이를 비춘다. 바로 앞의 말부터 보던 것이면 다시 멈추지 않는다.
    fn glance(scene: Scene, line: usize) -> u32 {
        let fresh = |look: &tale::Look| line == 0 || tale::look(scene, line - 1) != Some(*look);
        if let Some(ticks) = keep::tale::beat(scene, line) { ticks } else if tale::look(scene, line).filter(fresh).is_some() { tale::GLANCE } else { tale::pause(scene, line) }
    }

    /// 저마다 등을 내밀어야 넘어가는 대사면, 이번에 `presses`를 누른 사람까지 다 내밀었는지. 아니면 `None`이다. 없는 사람은 스스로 내민다.
    pub(crate) fn give(&mut self, here: [bool; 2], presses: [bool; 2]) -> Option<bool> {
        if !keep::tale::hands(self.scene, self.line) || !self.typed() {
            return None;
        }
        for i in 0..2 {
            self.gave[i] |= presses[i] || !here[i];
        }
        Some(self.gave == [true; 2] || self.age > keep::tale::PATIENCE)
    }

    /// 시작할 때 혼자였는지.
    pub(crate) fn alone(&self) -> bool {
        self.alone
    }

    /// 저마다 등을 내미는 대사면 누가 이미 내밀었는지.
    pub fn offers(&self) -> Option<[bool; 2]> {
        keep::tale::hands(self.scene, self.line).then_some(self.gave)
    }

    /// 글자가 나오는 중이면 모두 보여 주고, 다 나왔으면 다음 대사로 넘어간다. 끝났으면 `false`.
    pub fn advance(&mut self) -> bool {
        if !self.typed() {
            self.ticks = self.line().text.chars().count() as u32 * TYPE_TICKS;
            return true;
        }
        let handed = keep::tale::hands(self.scene, self.line);
        self.line += 1;
        self.ticks = 0;
        self.age = 0;
        let last = self.scene == Scene::Won(Place::Roof) && self.line == self.spoken().count();
        let leave = matches!(self.scene, Scene::Cellar(4 | 5)) && self.over();
        self.wait = if leave { keep::tale::RISE } else if self.hush().is_some() { tale::BEAT } else if last { tale::AFTER + tale::LEAVE } else if handed { keep::tale::HUSH } else { Self::glance(self.scene, self.line) };
        self.wait > 0 || !self.over()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 새 층의 이야기 모두.
    #[test]
    fn every_scene_ends_and_nobody_absent_speaks() {
        let floors = crate::castle::FLOORS.into_iter().flat_map(|p| [Scene::Enter(p), Scene::Boss(p), Scene::Won(p)]);
        let folks = crate::castle::FLOORS.map(Speaker::Boss).into_iter().chain([Speaker::Greng, Speaker::Gatekeeper, Speaker::Seogi, Speaker::Byeotnwi]);
        let chats = folks.flat_map(|who| (0..chat::chats(who).len()).map(move |n| Scene::Chat(who, n)));
        let guest = (chat::GUEST..chat::chats(Speaker::Boss(Place::Crystal)).len()).map(|n| Scene::Chat(Speaker::Boss(Place::Crystal), n));
        let sights = [(Place::Roof, tale::SIGHTS.len()), (Place::Belfry, 1), (Place::Glass, glass::tale::SIGHTS.len()), (Place::Keep, keep::tale::SIGHTS.len()), (Place::Steeple, steeple::tale::SIGHTS.len()), (Place::Summit, summit::tale::SIGHTS.len())];
        let sights = sights.into_iter().flat_map(|(p, many)| (0..many).map(move |n| Scene::Sight(p, n)));
        read(floors.chain(chats).chain(guest).chain(sights).chain((0..6).map(Scene::Cellar)).chain([Scene::Supper]).chain((0..3).map(Scene::Ask)));
    }

    /// 옛 층의 이야기. 그 글과 함께 지운다.
    #[test]
    fn every_old_scene_ends_and_nobody_absent_speaks() {
        let floors = crate::castle::PLACES.into_iter().flat_map(|p| [Scene::Enter(p), Scene::Boss(p), Scene::Won(p)]);
        let scenes = floors.chain([Scene::Start, Scene::Earth, Scene::Shop, Scene::Key, Scene::Exit, Scene::Ending]);
        let folks = crate::castle::PLACES.map(Speaker::Boss).into_iter().chain([Speaker::Keeper, Speaker::Princess, Speaker::Peddler(Place::Garden), Speaker::Peddler(Place::Clock), Speaker::Peddler(Place::Crystal), Speaker::Peddler(Place::Heart), Speaker::Peddler(Place::Throne), Speaker::Greng, Speaker::Gatekeeper]);
        let chats = folks.flat_map(|who| (0..chat::chats(who).len()).map(move |n| Scene::Chat(who, n)));
        let scenes = scenes.chain(chats).chain(crate::castle::PLACES.map(Scene::Favor)).chain([Scene::Meet(Place::Garden), Scene::Late(Place::Garden)]).chain((0..5).map(|n| Scene::Deal(Place::Garden, n))).chain([Scene::Meet(Place::Hub), Scene::Meet(Place::Clock), Scene::Late(Place::Clock)]).chain((0..3).flat_map(|n| [Scene::Deal(Place::Hub, n), Scene::Deal(Place::Clock, n)])).chain([Place::Crystal, Place::Heart].into_iter().flat_map(|p| [Scene::Meet(p), Scene::Late(p)].into_iter().chain((0..6).map(move |n| Scene::Deal(p, n))))).chain([Scene::Meet(Place::Throne), Scene::Late(Place::Throne)]).chain((0..12).map(|n| Scene::Deal(Place::Throne, n)));
        read(scenes);
    }

    /// 끝까지 넘긴다.
    fn read(scenes: impl Iterator<Item = Scene>) {
        for scene in scenes.filter(|&s| Talk::any(s, true)) {
            // 대화 상자에는 세 줄까지 들어간다.
            assert!(scene.lines().iter().all(|l| l.text.chars().count() <= 70), "{scene:?}");
            for solo in [false, true] {
                let mut talk = Talk::new(scene, solo);
                let mut presses = 1;
                // 새 층에서는 없는 짝도 등의 그림자로 말한다.
                let absent = solo && !scene.both();
                assert!(talk.line().who != Speaker::Two || !absent);
                // 말이 끝난 뒤의 침묵은 누르지 않아도 지나간다.
                while talk.advance() && !talk.over() {
                    assert!(talk.line().who != Speaker::Two || !absent);
                    presses += 1;
                }
                assert!(talk.over());
                // 대사마다 한 번은 글자를 채우고 한 번은 넘긴다.
                assert_eq!(presses, talk.spoken().count() * 2, "{scene:?} {solo}");
            }
        }
    }
}
