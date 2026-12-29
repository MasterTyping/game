//! 체력, 성장, 무기. 경험치와 무기는 함께 쓰고 체력과 능력치는 각자다.

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

use crate::NOTICE_TICKS;
use crate::castle::Place;
use crate::level::EnemyKind;
use crate::sign::Prize;
use crate::spell::Spell;

const BASE_HP: f32 = 100.0;
const VIGOR_HP: f32 = 15.0;
const POWER_GAIN: f32 = 0.2;
const BREATH_GAIN: f32 = 0.125;
/// 숨을 아무리 길러도 이보다 빨리 공격할 수는 없다.
const FASTEST: f32 = 0.5;
pub const HIT: f32 = 15.0;
/// 밟기, 대시, 상자처럼 몸으로 부딪치는 공격은 한 번에 쓰러뜨린다.
pub const SMASH: f32 = 1000.0;

/// 자연의 네 원소. 약점을 찌르고, 같은 원소로 막힌 것을 연다. 들고 있는 원소에 따라 겉모습이 바뀐다.
#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize, Debug)]
pub enum Element {
    /// 무겁고 단단하다. 이것으로만 열리는 것은 없다.
    Earth,
    /// 먹구름을 날려 버린다.
    #[default]
    Wind,
    /// 쇠로 된 것을 녹인다.
    Fire,
    /// 씨앗을 발판으로 키운다.
    Water,
}

/// 배우는 차례. 고르는 차례와 버튼의 차례도 같다.
pub const ELEMENTS: [Element; 4] = [Element::Wind, Element::Water, Element::Earth, Element::Fire];

impl Element {
    /// 이 원소의 스킬을 쓰는 데 필요한 능력.
    pub fn skill(self) -> Skill {
        match self {
            Element::Wind => Skill::Wind,
            Element::Water => Skill::Water,
            Element::Earth => Skill::Earth,
            Element::Fire => Skill::Fire,
        }
    }
}

/// 배우는 능력. `Party::skills`에 있는 것만 쓸 수 있다.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Skill {
    /// 거친 벽에서만 된다.
    WallKick,
    DoubleJump,
    /// 구르기와 활공.
    Beast,
    Hook,
    Dash,
    Pound,
    /// 원소 스킬. 같은 원소라도 1P와 2P가 다른 것을 한다.
    Wind,
    Water,
    Earth,
    Fire,
}

impl Skill {
    pub fn name(self) -> &'static str {
        match self {
            Skill::WallKick => "벽차기",
            Skill::DoubleJump => "2단 점프",
            Skill::Beast => "변신",
            Skill::Hook => "갈고리",
            Skill::Dash => "대시",
            Skill::Pound => "내려찍기",
            Skill::Wind => "바람의 숨결",
            Skill::Water => "물의 숨결",
            Skill::Earth => "흙의 숨결",
            Skill::Fire => "불의 숨결",
        }
    }
}

/// 상점에서 파는 것.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Ware {
    /// 숨은 발판의 윤곽이 보인다.
    Lens,
    /// 더 높이 뛴다.
    Boots,
    /// 과일이 더 많이 회복시킨다.
    Basket,
    /// 둘 다 성장 점수를 얻는다.
    Cake,
    Weapon(usize),
}

/// 가방에서 물건이 놓이는 차례. 먹으면 없어지는 케이크는 들지 않는다.
pub const BAG: [Ware; 11] = [
    Ware::Weapon(0),
    Ware::Weapon(FAN),
    Ware::Weapon(HOPPER),
    Ware::Weapon(STAR),
    Ware::Weapon(BOULDER),
    Ware::Weapon(GUST),
    Ware::Weapon(FLAME),
    Ware::Weapon(TIDE),
    Ware::Lens,
    Ware::Boots,
    Ware::Basket,
];
/// 가방의 한 줄에 놓이는 칸과 모든 칸의 수. `BAG` 다음의 마지막 칸은 동전 주머니다.
pub const BAG_WIDE: usize = 4;
pub const BAG_CELLS: usize = BAG.len() + 1;

/// 검기와 마법이 날아가는 방식. 새 무기는 `WEAPONS`에 한 줄을 더하면 된다.
#[derive(Debug)]
pub struct Bubble {
    pub speed: f32,
    /// 초마다 속력이 줄어드는 비율.
    pub drag: f32,
    pub ticks: u32,
    pub radius: f32,
    /// 한 번에 나가는 개수와 이웃한 것 사이의 각도.
    pub count: u32,
    pub spread: f32,
    /// 적을 맞혀도 터지지 않고 지나간다.
    pub pierce: bool,
    /// 벽에 튕기는 횟수.
    pub bounces: u32,
    /// 가까운 적 쪽으로 도는 빠르기(초당 라디안).
    pub homing: f32,
    pub element: Option<Element>,
}

#[derive(Debug)]
pub struct Weapon {
    /// 1P가 드는 검과 2P가 드는 지팡이의 이름.
    pub names: [&'static str; 2],
    /// 둘을 함께 부르는 이름. 무기는 하나를 얻으면 두 사람이 다 갖는다.
    pub title: &'static str,
    pub about: &'static str,
    pub damage: f32,
    pub cooldown: u32,
    pub bubble: Bubble,
}

const PLAIN: Bubble = Bubble {
    speed: 36.0,
    drag: 0.8,
    ticks: 72,
    radius: 0.35,
    count: 1,
    spread: 0.0,
    pierce: false,
    bounces: 0,
    homing: 0.0,
    element: None,
};

pub const FAN: usize = 1;
pub const BOULDER: usize = 2;
pub const HOPPER: usize = 3;
pub const STAR: usize = 4;
pub const GUST: usize = 5;
pub const FLAME: usize = 6;
pub const TIDE: usize = 7;
pub const WEAPONS: [Weapon; 8] = [
    Weapon { names: ["길잡이 검", "길잡이 지팡이"], title: "길잡이 검과 지팡이", about: "곧고 멀리 날아간다", damage: 10.0, cooldown: 15, bubble: PLAIN },
    Weapon {
        names: ["세 갈래 검", "세 갈래 지팡이"], title: "세 갈래 검과 지팡이",
        about: "세 갈래가 부채꼴로 퍼진다",
        damage: 5.0,
        cooldown: 20,
        bubble: Bubble { count: 3, spread: 0.2, ticks: 45, ..PLAIN },
    },
    Weapon {
        names: ["흙의 검", "흙의 지팡이"], title: "흙의 검과 지팡이",
        about: "느리지만 크고, 적을 뚫고 나아간다",
        damage: 26.0,
        cooldown: 38,
        bubble: Bubble { speed: 16.0, drag: 0.4, ticks: 90, radius: 0.9, pierce: true, element: Some(Element::Earth), ..PLAIN },
    },
    Weapon {
        names: ["용수철 검", "용수철 지팡이"], title: "용수철 검과 지팡이",
        about: "벽에 세 번까지 튕긴다",
        damage: 9.0,
        cooldown: 15,
        bubble: Bubble { speed: 30.0, drag: 0.3, ticks: 100, bounces: 3, ..PLAIN },
    },
    Weapon {
        names: ["꼬마별 검", "꼬마별 지팡이"], title: "꼬마별 검과 지팡이",
        about: "가까운 적을 따라간다",
        damage: 12.0,
        cooldown: 18,
        bubble: Bubble { speed: 22.0, drag: 0.3, ticks: 90, radius: 0.3, homing: 9.0, ..PLAIN },
    },
    Weapon {
        names: ["바람의 검", "바람의 지팡이"], title: "바람의 검과 지팡이",
        about: "가장 빠르다. 먹구름을 날려 버린다",
        damage: 11.0,
        cooldown: 16,
        bubble: Bubble { speed: 46.0, drag: 0.2, ticks: 60, radius: 0.5, element: Some(Element::Wind), ..PLAIN },
    },
    Weapon {
        names: ["불의 검", "불의 지팡이"], title: "불의 검과 지팡이",
        about: "불길이 적을 따라간다. 쇠를 녹인다",
        damage: 10.0,
        cooldown: 18,
        bubble: Bubble { speed: 24.0, drag: 0.2, ticks: 80, radius: 0.4, homing: 6.0, element: Some(Element::Fire), ..PLAIN },
    },
    Weapon {
        names: ["물의 검", "물의 지팡이"], title: "물의 검과 지팡이",
        about: "두 물줄기가 튕긴다. 씨앗을 발판으로 키운다",
        damage: 7.0,
        cooldown: 18,
        bubble: Bubble { speed: 26.0, count: 2, spread: 0.16, bounces: 1, element: Some(Element::Water), ..PLAIN },
    },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stat {
    Power,
    Vigor,
    Breath,
}

pub const STATS: [(Stat, &str, &str); 3] = [
    (Stat::Power, "힘", "검기와 마법이 20% 더 세진다"),
    (Stat::Vigor, "체력", "최대 체력이 15 늘어난다"),
    (Stat::Breath, "숨", "12% 더 빨리 공격한다. 네 번까지 오른다"),
];

/// 한 사람의 상태. 나갔다 들어와도 남는다.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Hero {
    pub hp: f32,
    /// 아직 쓰지 않은 성장 점수.
    pub points: u32,
    pub stats: [u32; 3],
    /// `WEAPONS`의 번호.
    pub weapon: usize,
    /// 고른 원소 스킬.
    #[serde(default)]
    pub element: Element,
}

impl Default for Hero {
    fn default() -> Self {
        Self { hp: BASE_HP, points: 0, stats: [0; 3], weapon: 0, element: Element::default() }
    }
}

impl Hero {
    pub fn stat(&self, stat: Stat) -> u32 {
        self.stats[stat as usize]
    }

    pub fn max_hp(&self) -> f32 {
        BASE_HP + VIGOR_HP * self.stat(Stat::Vigor) as f32
    }

    pub fn damage(&self) -> f32 {
        WEAPONS[self.weapon].damage * (1.0 + POWER_GAIN * self.stat(Stat::Power) as f32)
    }

    pub fn cooldown(&self) -> u32 {
        let faster = (1.0 - BREATH_GAIN * self.stat(Stat::Breath) as f32).max(FASTEST);
        (WEAPONS[self.weapon].cooldown as f32 * faster).round() as u32
    }

    /// 실제로 회복한 양.
    pub fn heal(&mut self, amount: f32) -> f32 {
        let before = self.hp;
        self.hp = (self.hp + amount).min(self.max_hp());
        self.hp - before
    }

    /// 기절했다 돌아오면 절반에서 다시 시작한다. 떨어졌을 뿐이면 그대로다.
    pub(crate) fn recover(&mut self) {
        if self.hp <= 0.0 {
            self.hp = self.max_hp() / 2.0;
        }
    }

    /// 성장 점수 하나를 쓴다. 점수가 없거나 더 올려도 소용없으면 `false`.
    pub fn raise(&mut self, stat: Stat) -> bool {
        let full = stat == Stat::Breath && 1.0 - BREATH_GAIN * self.stat(stat) as f32 <= FASTEST;
        if self.points == 0 || full {
            return false;
        }
        self.points -= 1;
        self.stats[stat as usize] += 1;
        // 기절한 동안 올려도 돌아올 때 절반을 회복하게 0으로 둔다.
        if stat == Stat::Vigor && self.hp > 0.0 {
            self.hp += VIGOR_HP;
        }
        true
    }
}

/// 둘이 함께 쌓는 것.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct Party {
    pub level: u32,
    pub xp: u32,
    /// 가지고 있는 무기의 번호.
    pub weapons: Vec<usize>,
    pub purse: u32,
    /// 산 물건. 무기는 `weapons`에 있다.
    pub wares: Vec<Ware>,
    /// 보스를 이긴 층과 끝까지 간 새 방.
    pub cleared: Vec<Place>,
    #[serde(default)]
    pub skills: Vec<Skill>,
    /// 보스 뒤의 등롱에서 성장 점수를 받은 층.
    #[serde(default)]
    pub signs: Vec<Place>,
    /// 안뜰에서 주운 동전의 자리. 안뜰은 늘 새로 지으므로 따로 적는다.
    #[serde(default)]
    pub trove: Vec<[i32; 3]>,
    /// 놀이로 물건을 거저 얻은 가게와, 그 물건을 벌써 골랐는지. 가게마다 한 번뿐이다.
    #[serde(default)]
    pub deals: Vec<(Place, bool)>,
    /// 외상으로 가져가고 아직 갚지 않은 동전. 보스를 이기면 잊는다.
    #[serde(default)]
    pub debt: u32,
    /// 안뜰로 돌아와 앉는 것을 본 의자의 수. 한 번 앉은 의자는 다시 내려오지 않는다.
    #[serde(default)]
    pub chairs: usize,
}

impl Default for Party {
    fn default() -> Self {
        Self { level: 1, xp: 0, weapons: vec![0], purse: 0, wares: vec![], cleared: vec![], skills: vec![], signs: vec![], trove: vec![], deals: vec![], debt: 0, chairs: 0 }
    }
}

impl Party {
    pub(crate) fn learn(&mut self, skill: Skill) {
        if !self.skills.contains(&skill) {
            self.skills.push(skill);
        }
    }

    /// 층을 끝낸 것으로 적고, 거기서 얻는 능력을 건너뛰었으면 마저 준다.
    pub(crate) fn clear(&mut self, place: Place) {
        if !self.cleared.contains(&place) {
            self.cleared.push(place);
        }
        place.skills().iter().for_each(|&s| self.learn(s));
    }

    /// 다음 레벨까지 모아야 하는 경험치.
    pub fn goal(&self) -> u32 {
        30 + 20 * (self.level - 1)
    }

    /// 오른 레벨 수.
    pub fn gain(&mut self, xp: u32) -> u32 {
        let before = self.level;
        self.xp += xp;
        while self.xp >= self.goal() {
            self.xp -= self.goal();
            self.level += 1;
        }
        self.level - before
    }

    pub fn own(&mut self, weapon: usize) {
        if !self.weapons.contains(&weapon) {
            self.weapons.push(weapon);
        }
    }

    pub fn has(&self, ware: Ware) -> bool {
        match ware {
            Ware::Weapon(weapon) => self.weapons.contains(&weapon),
            // 케이크는 몇 번이고 살 수 있다.
            Ware::Cake => false,
            _ => self.wares.contains(&ware),
        }
    }

    /// 돈이 모자라면 `false`.
    pub(crate) fn buy(&mut self, ware: Ware, price: u32) -> bool {
        let Some(left) = self.purse.checked_sub(price) else { return false };
        self.purse = left;
        match ware {
            Ware::Weapon(weapon) => self.own(weapon),
            _ => self.wares.push(ware),
        }
        true
    }

    /// 가진 무기 가운데 다음 것.
    pub fn after(&self, weapon: usize) -> usize {
        self.turn(weapon, 1)
    }

    /// 얻은 차례로 둥글게 놓고 `by`만큼 돌린 자리의 무기.
    pub fn turn(&self, weapon: usize, by: i32) -> usize {
        let at = self.weapons.iter().position(|&w| w == weapon).unwrap_or(0) as i32;
        self.weapons[(at + by).rem_euclid(self.weapons.len() as i32) as usize]
    }
}

/// 적의 체력과 경험치.
pub fn enemy(kind: EnemyKind) -> (f32, u32) {
    match kind {
        EnemyKind::Chaser => (20.0, 12),
        EnemyKind::Spiky => (30.0, 18),
    }
}

/// 화면에 잠깐 보여 줄 일. 규칙에는 쓰지 않는다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// 사람을 싼 방울이나 공, 보스가 던진 것이 터졌다. 값은 반지름.
    Pop(f32),
    /// 쏜 것이 맞거나 다해 스러졌다. `who`가 쏜 사람이다.
    Spent { who: usize, radius: f32, element: Option<Element> },
    /// 보스가 떨어뜨린 것이 바닥에 부딪쳤다. 값은 반지름.
    Crash(f32),
    Damage(f32),
    /// 약점을 맞혔다.
    Weak(f32),
    /// 보스가 지키는 중이라 거의 듣지 않는다.
    Guarded,
    /// 보스를 지키던 장치가 무너졌다.
    Broken,
    /// 너새가 쥔 줄이 끊겼다. 알림의 자리는 끊긴 매듭이고, 값은 `garden::nest::low`다.
    Snapped(bool),
    /// 나는 보스를 쏴서 떨어뜨렸다.
    Downed,
    /// 보스가 쓰러졌다.
    Fanfare,
    Hurt(f32),
    Heal(f32),
    LevelUp,
    /// 무기를 주웠다.
    Pick,
    /// 동전 한 닢이 난 자리. 주운 자리나 쓰러진 적의 자리다.
    Coin,
    /// 열쇠가 있던 자리.
    Key,
    Bought,
    /// 이정표에 불이 들어왔다.
    Saved,
    /// 아직 배우지 않은 능력의 버튼을 눌렀다.
    Locked(Skill),
    /// 매끈한 벽을 차려 했다.
    Slip,
    /// 적이 방울 속에서 잠들었다.
    Sleep,
    /// 공을 찼다.
    Kick,
    /// 구르던 공이 벽에 부딪쳤다. 값은 튕긴 횟수.
    Bounce(u32),
    /// 체력이 다해 쓰러졌다.
    Faint,
    /// 숨은 문이 드러났다.
    Secret,
    /// 구슬이 터지며 능력을 배웠다.
    Learned(Skill),
    /// 등롱이 떨어지기 시작했다.
    Whistle,
    /// 등롱을 쳤다. 값은 친 횟수.
    Knock(u32),
    /// 등롱이 박혔다. 이어 쳐서 더 받은 동전이 따라온다.
    Prize(Prize, u32),
    /// 원소 스킬을 썼다.
    Cast(Spell),
    /// 스킬이 들을 자리가 아니다.
    Fizzle,
    /// 기름이 터졌다.
    Blast,
    /// 바람 단지를 열었다.
    Uncork,
    /// 대시로 얼음을 뚫었다. 알림의 자리는 몸이 닿은 데고, 여기에는 깨진 판의 가운데와 크기와 돌아간 각도와 대시한 쪽을 적는다. 판은 이미 치웠다.
    Shatter { middle: Vec3, half: Vec3, rot: Quat, way: Vec3 },
    /// 원소의 봉인이 풀렸다. 던진 불씨는 `wait`틱 뒤에 닿는다.
    Unseal { element: Element, half: Vec3, wait: u32 },
    /// 종, 바람개비, 물받이, 화로를 제대로 맞혔다.
    Struck,
    /// 상자를 들거나 던졌다.
    Heave,
    /// 던진 상자가 떨어졌다. 값은 떨어진 빠르기(m/s).
    Thud(f32),
    /// 층의 장치에서 일어난 일. 번호의 뜻과 그림과 소리는 층마다 제 `cues.rs`에 적는다.
    Cue(u8),
}

impl Event {
    /// 화면에 남아 있는 틱. 배운 능력은 이름을 읽을 틈을 더 주고, 쓰러지는 보스는 잇따라 터진다.
    pub fn ticks(self) -> u32 {
        if matches!(self, Event::Learned(_) | Event::Prize(..) | Event::Fanfare) { NOTICE_TICKS * 3 } else { NOTICE_TICKS }
    }

    /// 알린 뒤 정말로 부딪치기까지의 틱.
    pub fn late(self) -> u32 {
        if let Event::Unseal { wait, .. } = self { wait } else { 0 }
    }
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub event: Event,
    pub pos: Vec3,
    pub tick: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_carries_over_and_can_skip_levels() {
        let mut party = Party::default();
        assert_eq!((party.gain(29), party.level), (0, 1));
        assert_eq!((party.gain(6), party.level, party.xp), (1, 2, 5));
        // 45 + 70을 한 번에 넘긴다.
        assert_eq!((party.gain(120), party.level, party.xp), (2, 4, 5));
    }

    #[test]
    fn points_buy_stats_only_once() {
        let mut hero = Hero { points: 2, ..Default::default() };
        assert!(hero.raise(Stat::Vigor) && hero.raise(Stat::Power) && !hero.raise(Stat::Power));
        assert_eq!((hero.max_hp(), hero.hp), (115.0, 115.0));
        assert!((hero.damage() - 12.0).abs() < 1e-3);
        assert_eq!(hero.heal(30.0), 0.0);
        let mut fainted = Hero { hp: 0.0, points: 1, ..Default::default() };
        fainted.raise(Stat::Vigor);
        fainted.recover();
        assert_eq!(fainted.hp, 57.5);
        // 숨을 끝없이 올려도 한도에서 멈춘다.
        hero.stats[Stat::Breath as usize] = 50;
        assert_eq!(hero.cooldown(), 8);
    }

    #[test]
    fn every_weapon_goes_around_in_order() {
        let mut party = Party::default();
        assert_eq!(party.after(0), 0);
        party.own(STAR);
        party.own(FAN);
        party.own(FAN);
        assert_eq!([party.after(0), party.after(STAR), party.after(FAN)], [STAR, FAN, 0]);
        assert_eq!([party.turn(0, -1), party.turn(FAN, -1)], [FAN, STAR]);
    }
}
