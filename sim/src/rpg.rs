//! 체력, 성장, 무기. 경험치와 무기는 함께 쓰고 체력과 능력치는 각자다.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::level::EnemyKind;

const BASE_HP: f32 = 100.0;
const VIGOR_HP: f32 = 15.0;
const POWER_GAIN: f32 = 0.2;
const BREATH_GAIN: f32 = 0.08;
/// 숨을 아무리 길러도 이보다 빨리 불 수는 없다.
const FASTEST: f32 = 0.5;
pub const HIT: f32 = 15.0;
/// 밟기, 대시, 상자처럼 몸으로 부딪치는 공격은 한 번에 쓰러뜨린다.
pub const SMASH: f32 = 1000.0;

/// 비눗방울이 날아가는 방식. 새 무기는 `WEAPONS`에 한 줄을 더하면 된다.
#[derive(Debug)]
pub struct Bubble {
    pub speed: f32,
    /// 초마다 속력이 줄어드는 비율.
    pub drag: f32,
    pub ticks: u32,
    pub radius: f32,
    /// 한 번에 부는 개수와 이웃한 방울 사이의 각도.
    pub count: u32,
    pub spread: f32,
    /// 적을 맞혀도 터지지 않고 지나간다.
    pub pierce: bool,
    /// 벽에 튕기는 횟수.
    pub bounces: u32,
    /// 가까운 적 쪽으로 도는 빠르기(초당 라디안).
    pub homing: f32,
}

#[derive(Debug)]
pub struct Weapon {
    pub name: &'static str,
    pub about: &'static str,
    pub damage: f32,
    pub cooldown: u32,
    pub bubble: Bubble,
}

const PLAIN: Bubble =
    Bubble { speed: 36.0, drag: 0.8, ticks: 72, radius: 0.35, count: 1, spread: 0.0, pierce: false, bounces: 0, homing: 0.0 };

pub const FAN: usize = 1;
pub const GIANT: usize = 2;
pub const HOPPER: usize = 3;
pub const STAR: usize = 4;
pub const WEAPONS: [Weapon; 5] = [
    Weapon { name: "비눗방울 대롱", about: "곧고 멀리 날아간다", damage: 10.0, cooldown: 15, bubble: PLAIN },
    Weapon {
        name: "부채 대롱",
        about: "세 방울이 부채꼴로 퍼진다",
        damage: 7.0,
        cooldown: 20,
        bubble: Bubble { count: 3, spread: 0.2, ticks: 45, ..PLAIN },
    },
    Weapon {
        name: "왕방울 대롱",
        about: "느리지만 크고, 적을 뚫고 지나간다",
        damage: 18.0,
        cooldown: 38,
        bubble: Bubble { speed: 16.0, drag: 0.4, ticks: 90, radius: 0.9, pierce: true, ..PLAIN },
    },
    Weapon {
        name: "통통 대롱",
        about: "벽에 세 번까지 튕긴다",
        damage: 9.0,
        cooldown: 15,
        bubble: Bubble { speed: 30.0, drag: 0.3, ticks: 100, bounces: 3, ..PLAIN },
    },
    Weapon {
        name: "꼬마별 대롱",
        about: "가까운 적을 따라간다",
        damage: 8.0,
        cooldown: 18,
        bubble: Bubble { speed: 22.0, drag: 0.3, ticks: 90, radius: 0.3, homing: 9.0, ..PLAIN },
    },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stat {
    Power,
    Vigor,
    Breath,
}

pub const STATS: [(Stat, &str, &str); 3] = [
    (Stat::Power, "힘", "방울이 20% 더 아프다"),
    (Stat::Vigor, "체력", "최대 체력이 15 늘어난다"),
    (Stat::Breath, "숨", "8% 더 빨리 분다"),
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
}

impl Default for Hero {
    fn default() -> Self {
        Self { hp: BASE_HP, points: 0, stats: [0; 3], weapon: 0 }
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

    /// 성장 점수 하나를 쓴다. 점수가 없으면 `false`.
    pub fn raise(&mut self, stat: Stat) -> bool {
        if self.points == 0 {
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
}

impl Default for Party {
    fn default() -> Self {
        Self { level: 1, xp: 0, weapons: vec![0] }
    }
}

impl Party {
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

    /// 가진 무기 가운데 다음 것.
    pub fn after(&self, weapon: usize) -> usize {
        let at = self.weapons.iter().position(|&w| w == weapon).unwrap_or(0);
        self.weapons[(at + 1) % self.weapons.len()]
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
    /// 방울이 터졌다. 값은 방울의 반지름.
    Pop(f32),
    Damage(f32),
    Hurt(f32),
    Heal(f32),
    LevelUp,
    /// 이정표에 불이 들어왔다.
    Saved,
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
    }
}
