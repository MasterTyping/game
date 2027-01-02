//! 팔랑의 무대: 구름 위의 둥근 바람 언덕. 자리는 언덕의 가운데부터 잰다.
//!
//! 가운데에 무너진 풍차, 둘레에 떠 있는 돌단 셋과 저마다의 바람기둥. 여섯째 단계에서 회오리가 바깥 고리를 앗아 가고,
//! 머리 위에서 돌던 풍차 날개가 내려와 돌단과 돌단 사이를 잇는 길이 된다.
//!
//! 방울과 점프만으로도 이긴다. 원소 스킬은 팔랑의 동작마다 짝이 있어 돕는다.
//! - 떨어지는 씨앗과 건초: 돌풍이 팔랑에게 돌려보내고, 비틀거리는 동안 짝이 쏜다.
//! - 회오리: 물줄기로 적셔 얼리면 딛고 막는 얼음 기둥이 된다.
//! - 건초와 낮은 돌진: 기름을 붓고 불씨로 터뜨린다.
//! - 높은 비행: 회오리로 띄운 짝을 돌풍으로 던져 위에서 덮친다.
//! - 낮은 돌진과 바람: 돌기둥이 들이받게 하고 바람을 막는다. 덩굴은 돌단까지 다리를 놓는다.

use std::ops::Range;

use glam::{Quat, Vec2, Vec3};

use crate::arena::{ALWAYS, Shape};
use crate::boss::{Boss, HazardKind, Prop, PropKind};
use crate::camera::View;
use crate::castle::{Place, Wind};
use crate::level::{Level, Look};
use crate::rpg::Event;
use crate::spell::{Mark, Spell, Spells};
use crate::{DT, Input, World};

use super::{DAZE, LANE_HALF, act};

pub(crate) const WIDE: f32 = 56.0;
/// 처음 언덕의 반지름과, 회오리가 바깥을 앗아 간 뒤의 반지름.
pub const RIM: f32 = 25.0;
pub const CORE: f32 = 15.0;
/// 풍차 탑의 반지름과 높이.
pub const TOWER: [f32; 2] = [3.2, 14.0];
/// 돌단이 놓인 쪽(라디안), 가운데에서의 거리, 윗면의 높이, 반쪽 너비.
pub const DECKS: [f32; 3] = [0.9, 3.0, 5.1];
pub const DECK: [f32; 3] = [19.0, 5.2, 2.6];
/// 바람기둥은 돌단에서 이만큼 돌아간 곳에 있다.
pub const DRAFT: f32 = 0.31;
/// 내려온 날개의 발판: 가운데에서의 거리, 뻗은 반쪽, 폭의 반쪽.
pub const SAIL: [f32; 3] = [20.0, 4.6, 2.2];
/// 날개가 도는 빠르기(초당 라디안)와, 처음에 떠 있는 높이.
const SAIL_TURN: f32 = 0.16;
pub const SAIL_HIGH: f32 = 11.0;
/// 회오리가 바깥을 앗아 가는 단계.
pub(crate) const LOST: u32 = 5;
/// 팔랑이 처음 떠 있는 자리.
const HOME: Vec3 = Vec3::new(-12.0, 1.8, 0.0);

/// 돌풍으로 돌려보낸 씨앗과 건초, 불이 붙어 날아간 건초의 피해.
const SEED_POWER: f32 = 15.0;
const GUST_POWER: f32 = 40.0;
const FIRE_POWER: f32 = 80.0;
/// 땅에 닿기 이만큼 전부터 씨앗을 되돌릴 수 있다. 떨어지는 것은 반 초라 조금 일러도 듣는다.
const EARLY: u32 = 15;
/// 회오리가 흠뻑 젖는 데 걸리는 초.
const SOAK: f32 = 0.8;

/// 언덕의 가운데.
pub fn center(b: &Boss) -> Vec3 {
    b.home - HOME
}

/// 가운데에서 `turn` 쪽으로 `far`만큼 떨어진 자리.
pub fn spot(turn: f32, far: f32) -> Vec3 {
    Quat::from_rotation_y(turn) * Vec3::X * far
}

/// `spot`이 `v`가 되는 쪽.
pub fn toward(v: Vec3) -> f32 {
    (-v.z).atan2(v.x)
}

/// 들어오는 문은 옆을 본다. 언덕을 보는 화면과 막 들어선 사람 사이를 가리지 않는다.
pub(super) fn door(at: f32) -> Vec3 {
    Vec3::new(at + WIDE / 2.0 - RIM + 2.5, 0.0, 5.0)
}

pub(super) fn exit(at: f32) -> f32 {
    at + WIDE / 2.0 + RIM - 3.5
}

pub(super) fn build(l: &mut Level, at: f32, body: f32) {
    let c = Vec3::X * (at + WIDE / 2.0);
    l.stage_mut().center = Some(c);
    l.stage_mut().posts.push((c, TOWER[0]));
    l.disc(c, CORE, 0.0, 2.0);
    l.disc(c + Vec3::Y * TOWER[1], TOWER[0], 0.0, TOWER[1]);
    let lost: Range<u32> = 0..LOST;
    // 바깥 고리는 여덟 조각이 서쪽부터 차례로 떨어진다.
    let ring = l.disc(c, RIM, CORE - 0.5, 2.0);
    for (n, part) in ring.chunks(2).enumerate() {
        l.piece(part, lost.clone(), Vec3::NEG_Y * 45.0, 0.0, (n as u32 + 4) % 8 * 14);
    }
    for n in l.disc(c + Vec3::Y * 60.0, RIM + 2.0, RIM, 66.0) {
        l.blocks[n].look = Look::Unseen;
    }
    let [far, long, half] = SAIL;
    for n in 0..4 {
        let sail = l.wall(c + Vec3::new(far - long, -0.5, -half), c + Vec3::new(far + long, 0.0, half), Look::Unseen);
        let turn = Quat::from_rotation_y(n as f32 * std::f32::consts::FRAC_PI_2);
        (l.blocks[sail].center, l.blocks[sail].rot) = (c + turn * (l.blocks[sail].center - c), turn);
        l.piece(&[sail], LOST..u32::MAX, Vec3::Y * SAIL_HIGH, SAIL_TURN, 180);
    }
    // 구멍은 탑이고, 고리는 안쪽과 조금 겹친다.
    l.plot(c, Shape::Round { radius: CORE, hole: TOWER[0] }, ALWAYS);
    l.plot(c, Shape::Round { radius: RIM, hole: CORE - 1.0 }, lost);
    let [far, top, half] = DECK;
    for turn in DECKS {
        let deck = c + spot(turn, far) + Vec3::Y * top;
        l.slab(deck, Vec2::splat(half * 2.0), Look::Stage);
        l.plot(deck, Shape::Box(Vec2::splat(half)), ALWAYS);
        l.floor_mut().winds.push(Wind { pos: c + spot(turn + DRAFT, far), radius: 1.7, height: top + 1.4, group: None, on: true, anyone: true });
        // 바깥이 무너진 뒤에도 덩굴로 건너온다.
        let inward = -spot(turn, 1.0);
        l.anchor(deck + inward * ((half - 0.3) / inward.abs().max_element()), None);
        l.add_fruit(deck + Vec3::Y * 0.6, false);
    }
    // 바깥이 사라지면 바람 그물이 떨어진 사람을 돌려보낸다.
    l.net([at, at + WIDE], [-WIDE / 2.0, WIDE / 2.0], -3.9);
    let floor = l.floor_mut();
    floor.camps.push(door(at) + Vec3::new(1.5, 0.0, -5.0));
    floor.boss = Some(Boss::new(Place::Garden, c + HOME, body, 1700.0));
    // 들어서면 언덕 전체가 구름 위에 떠 있는 모습부터 보인다.
    floor.reveals.push((6, View::fixed(c + Vec3::new(-46.0, 25.0, 30.0), c + Vec3::Y * 2.0)));
}

/// 낮게 달려오던 팔랑이 세워 둔 기둥을 들이받으면 비틀거리고 기둥은 부서진다.
pub(crate) fn crash(b: &mut Boss, spells: &mut Spells) {
    if b.act != act::SWOOP || b.dazed > 0 || super::rushed(b) == 0.0 {
        return;
    }
    let (at, wide) = (b.pos, b.radius + crate::spell::PILLAR_HALF.x);
    if let Some(post) = [&mut spells.pillar, &mut spells.ice].into_iter().flatten().find(|p| (p.foot - at).with_y(0.0).length() < wide) {
        post.until = 0;
        b.daze(DAZE);
    }
}

impl World {
    /// 돌풍에 휩쓸린 씨앗과 건초는 팔랑에게 날아가고 공은 흩어진다. 번호는 저마다의 목록에서의 자리다.
    pub(crate) fn return_seeds(&mut self, hazards: &[usize], things: &[usize]) {
        let Some(floor) = &mut self.level.floor else { return };
        let mut n = 0;
        floor.hazards.retain(|h| {
            n += 1;
            let seed = h.kind == HazardKind::Rock && h.ticks + EARLY >= h.life;
            if !hazards.contains(&(n - 1)) || !seed && h.kind != HazardKind::Orb {
                return true;
            }
            if seed {
                let mut hay = Prop::new(PropKind::Bale, h.pos + Vec3::Y * h.height().max(1.0), h.size, 1.0, 600);
                fling(&mut hay, SEED_POWER);
                floor.props.push(hay);
            }
            false
        });
        for &n in things {
            fling(&mut floor.props[n], GUST_POWER);
        }
    }

    /// 물줄기를 맞는 한 틱.
    pub(crate) fn soak_twister(&mut self, n: usize) {
        let h = &mut self.level.floor_mut().hazards[n];
        h.reach = (h.reach - DT / SOAK).max(0.0);
    }

    /// 젖은 회오리는 그 자리에서 얼음 기둥이 된다.
    pub(crate) fn freeze_twister(&mut self, n: usize) {
        let floor = self.level.floor_mut();
        let h = floor.hazards.remove(n);
        let foot = floor.stage.land(h.pos, 1.5);
        self.raise_ice(foot);
    }

    /// 폭발은 건초에 불을 붙여 날리고, 낮게 달려오던 팔랑을 넘어뜨린다.
    pub(crate) fn burn_hay(&mut self, at: Vec3, reach: f32) {
        let Some(floor) = &mut self.level.floor else { return };
        floor.props.iter_mut().filter(|p| p.pos.distance(at) < reach + p.size).for_each(|p| fling(p, FIRE_POWER));
        let caught = floor.fighting().filter(|b| b.kind == Place::Garden && b.act == act::SWOOP && b.pos.distance(at) < reach + b.radius);
        if let Some(to) = caught.map(|b| b.pos) {
            self.topple(to);
        }
    }

    /// 덮치거나 터뜨린 보스가 떨어져 비틀거린다.
    pub(crate) fn topple(&mut self, at: Vec3) {
        let boss = self.level.floor.as_mut().and_then(|f| f.boss.as_mut());
        let Some(boss) = boss.filter(|b| b.hp > 0.0 && b.shield == 0 && b.dazed == 0) else { return };
        boss.daze(DAZE);
        self.notify(Event::Downed, at + Vec3::Y);
    }
}

/// 건초를 보스에게 날린다. 너새의 그물은 벗겨 낸다.
fn fling(p: &mut Prop, power: f32) {
    if p.kind == PropKind::Bale && p.flung.is_none() {
        (p.flung, p.life) = (Some(power), p.ticks + 180);
    } else if super::nest::net(p) && p.hp > 0.0 {
        // 너새의 그물은 바람에 걷혀 매단 더미만 남는다.
        p.life = p.ticks + 1;
    }
}

/// 자동 입력이 싸우다가 틈이 나면 쓰는 스킬. 배우지 않았으면 방울만 쏜다.
pub(crate) fn conjure(w: &World, i: usize, boss: &Boss, mut input: Input) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return input };
    let to = |at: Vec3| (at - p.pos).with_y(0.0);
    let near = |at: Vec3, far: Range<f32>| far.contains(&to(at).length()) && to(at).normalize_or(p.facing).dot(p.facing) > 0.85;
    let mut hay = floor.props.iter().filter(|q| q.kind == PropKind::Bale && q.flung.is_none());
    let seed = floor.hazards.iter().any(|h| h.kind == HazardKind::Rock && h.ticks + 5 >= h.life && near(h.pos, 0.0..8.0));
    // 너새의 지붕에서는 놓인 더미도 불어 돌려준다.
    let stack = boss.kind == Place::Roof && floor.props.iter().any(|q| q.kind == PropKind::Bale && q.flung.is_none() && near(q.pos, 0.0..8.0));
    let sees = |spell, want: fn(&Mark) -> bool| w.mark(i, spell).is_some_and(|m| want(&m.1));
    let twister = |m: &Mark| matches!(m, Mark::Twister(_));
    let blocks = super::lane(boss).filter(|_| super::rushed(boss) == 0.0).is_some_and(|lane| {
        ((p.pos + p.facing * 2.6 - lane.center).with_y(0.0).length() - lane.radius).abs() < LANE_HALF
    });
    let wants = [
        (Spell::Gust, seed || stack),
        (Spell::Frost, sees(Spell::Frost, twister)),
        (Spell::Jet, sees(Spell::Jet, twister)),
        (Spell::Ember, sees(Spell::Ember, |m| matches!(m, Mark::Oil(_)))),
        (Spell::Oil, floor.spells.oils.is_empty() && hay.any(|q| near(q.pos, 3.0..7.0))),
        (Spell::Pillar, blocks && p.ground.is_some()),
    ];
    let own = |spell: Spell| Spell::of(spell.element(), i) == spell;
    let Some((spell, _)) = wants.into_iter().find(|&(spell, now)| now && (own(spell) || w.solo())) else { return input };
    let Some(element) = w.element(i).filter(|_| w.elements(i).any(|e| e == spell.element())) else { return input };
    if element != spell.element() {
        input.pick = Some(spell.element());
        return input;
    }
    // 물줄기는 누르고 있어야 하고 나머지는 눌렀다 떼야 다시 나간다.
    let press = |before: bool| spell == Spell::Jet || p.spell_wait == 0 && !before;
    if own(spell) { input.spell = press(p.held.spell) } else { input.other = press(p.held.other) }
    input
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::tests::arena;
    use crate::rpg::{ELEMENTS, Element};
    use crate::{RADIUS, State};
    use glam::Vec2;

    /// `phase`단계에서 팔랑이 동쪽 10m 앞에 떠 있는 싸움. 사람들은 서쪽을 등지고 나란히 선다.
    fn duel(who: &[usize], phase: u32, act: u32) -> World {
        duel_in(Place::Roof, who, phase, act)
    }

    /// 지붕에서는 바람만 쓰므로, 다른 원소의 싸움은 정원에서 본다. 정원과 함께 지운다.
    fn duel_in(place: Place, who: &[usize], phase: u32, act: u32) -> World {
        let mut w = arena(place, 0, who);
        let c = center(boss(&mut w));
        w.level.floor_mut().stage.phase = phase;
        who.iter().for_each(|&i| put(&mut w, i, c + Vec3::new(-10.0, 0.0, 8.0 + 2.0 * i as f32)));
        w.step([Input::IDLE; 2]);
        let b = boss(&mut w);
        (b.phase, b.hp, b.shield, b.beat, b.shown) = (phase, b.max * (0.96 - phase as f32 / 10.0), 0, 1, 2);
        (b.pos, b.facing) = (c + Vec3::new(0.0, 1.8, 8.0), Vec3::NEG_X);
        b.act(act);
        w
    }

    fn boss(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn put(w: &mut World, i: usize, feet: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.prev_pos, p.vel, p.facing) = (feet + Vec3::Y * RADIUS, feet + Vec3::Y * RADIUS, Vec3::ZERO, Vec3::X);
        (p.ground, p.spell_wait) = (Some(Vec3::Y), 0);
    }

    /// `i`가 제 원소 스킬을 한 번 쓴다.
    fn cast(w: &mut World, i: usize, element: Element) {
        w.heroes[i].element = element;
        w.players[i].as_mut().unwrap().spell_wait = 0;
        let mut inputs = [Input::IDLE; 2];
        w.step(inputs);
        inputs[i].spell = true;
        w.step(inputs);
    }

    fn until(w: &mut World, most: u32, done: impl Fn(&mut World) -> bool) -> bool {
        (0..most).any(|_| {
            w.step([Input::IDLE; 2]);
            done(w)
        })
    }

    /// 건초 하나를 `at`에 둔다.
    fn hay(w: &mut World, at: Vec3) {
        w.level.floor_mut().props.push(Prop::new(PropKind::Bale, at + Vec3::Y * super::super::BALE, super::super::BALE, super::super::BALE_HP, 720));
    }

    #[test]
    fn a_gust_returns_falling_seeds() {
        for (blow, act) in [(true, act::DRIFT), (false, act::DRIFT), (true, act::BOMBER)] {
            let mut w = duel(&[0], 4, act);
            let at = w.players[0].as_ref().unwrap().pos.with_y(0.0) + Vec3::X * 4.0;
            let mut rock = crate::boss::Hazard { kind: HazardKind::Rock, pos: at, prev_pos: at, vel: Vec3::ZERO, size: 0.9, grow: 0.0, ticks: 0, life: 10, way: Vec3::ZERO, turn: 0.0, wait: 0, reach: 1.0 };
            w.level.floor_mut().hazards.push(rock.clone());
            // 아직 멀리 있는 씨앗은 듣지 않는다.
            rock.life = 200;
            w.level.floor_mut().hazards.push(rock);
            let hp = boss(&mut w).hp;
            if blow {
                cast(&mut w, 0, Element::Wind);
                assert_eq!(w.level.floor_mut().hazards.iter().filter(|h| h.kind == HazardKind::Rock).count(), 1);
            }
            let hit = until(&mut w, 60, |w| boss(w).dazed > 0);
            assert_eq!((hit, boss(&mut w).hp <= hp - SEED_POWER), (blow, blow), "{act}");
        }
    }

    #[test]
    fn a_soaked_twister_freezes_into_a_step() {
        for wet in [true, false] {
            let mut w = duel_in(Place::Garden, &[0, 1], 5, act::DRIFT);
            boss(&mut w).pos.x += 6.0;
            let from = w.players[0].as_ref().unwrap().pos.with_y(0.0);
            let at = from + Vec3::X * 7.0;
            w.level.floor_mut().hazards.push(crate::boss::Hazard { kind: HazardKind::Twister, pos: at, prev_pos: at, vel: Vec3::ZERO, size: 0.9, grow: 0.0, ticks: 0, life: 480, way: Vec3::Z * 0.01, turn: 0.0, wait: 50, reach: 1.0 });
            w.heroes[0].element = Element::Water;
            let spray = Input { spell: wet, ..Input::IDLE };
            (0..60).for_each(|_| w.step([spray, Input::IDLE]));
            put(&mut w, 1, from + Vec3::Z * 1.0);
            cast(&mut w, 1, Element::Water);
            let floor = w.level.floor_mut();
            assert_eq!((floor.spells.ice.is_some(), floor.hazards.iter().any(|h| h.kind == HazardKind::Twister)), (wet, !wet));
            if wet {
                (0..30).for_each(|_| w.step([Input::IDLE; 2]));
                let top = w.level.ground_below(at + Vec3::Y * 6.0).unwrap();
                assert!((top.dist - 3.0).abs() < 0.1, "{}", top.dist);
                // 바깥이 무너지는 단계로 넘어가면 함께 사라진다.
                w.level.floor_mut().spells.crumble();
                w.step([Input::IDLE; 2]);
                assert!(w.level.floor_mut().spells.ice.is_none() && w.level.ground_below(at + Vec3::Y * 6.0).unwrap().dist > 5.5);
            }
        }
    }

    #[test]
    fn oiled_hay_burns_toward_palang() {
        for (oil, ember) in [(true, true), (true, false), (false, true)] {
            let mut w = duel_in(Place::Garden, &[0, 1], 4, act::DRIFT);
            let from = w.players[0].as_ref().unwrap().pos.with_y(0.0);
            hay(&mut w, from + Vec3::X * 5.0);
            let hp = boss(&mut w).hp;
            if oil {
                cast(&mut w, 0, Element::Fire);
                (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            }
            if ember {
                put(&mut w, 1, from + Vec3::Z);
                cast(&mut w, 1, Element::Fire);
            }
            let lit = until(&mut w, 90, |w| boss(w).dazed > 0);
            assert_eq!((lit, boss(&mut w).hp < hp - 60.0), (oil && ember, oil && ember), "{oil} {ember} {}", hp - boss(&mut w).hp);
        }
    }

    /// 2P의 회오리로 떠오른 사람을 1P가 던지면 높이 나는 팔랑도 떨어뜨린다. 회오리만으로는 제 힘으로 덮치지 못한다.
    #[test]
    fn whirl_and_gust_throw_someone_onto_a_flying_palang() {
        for blow in [true, false] {
            let mut w = duel(&[0, 1], 9, act::ACE);
            let c = center(boss(&mut w));
            (0..25).for_each(|_| w.step([Input::IDLE; 2]));
            let from = c + Vec3::new(-10.0, 0.0, 8.0);
            put(&mut w, 0, from);
            put(&mut w, 1, from);
            cast(&mut w, 1, Element::Wind);
            let whirl = w.level.floor_mut().spells.whirl.as_ref().unwrap().wind.pos;
            put(&mut w, 1, whirl);
            let mut done = false;
            for t in 0..150 {
                let b = boss(&mut w);
                (b.pos, b.ticks) = (from + Vec3::new(10.0, super::super::SKY, 0.0), 30);
                w.level.floor_mut().hazards.clear();
                put(&mut w, 0, from);
                w.heroes[0].element = Element::Wind;
                w.step([Input { spell: blow && t == 70, ..Input::IDLE }, Input::IDLE]);
                done |= boss(&mut w).dazed > 0;
                if done {
                    break;
                }
            }
            assert_eq!((done, w.players[1].as_ref().unwrap().state == State::Active), (blow, true));
        }
    }

    #[test]
    fn palang_rams_a_pillar_in_the_lane() {
        for post in [true, false] {
            let mut w = duel_in(Place::Garden, &[0], 4, act::SWOOP);
            assert!(until(&mut w, 60, |w| super::super::lane(boss(w)).is_some()));
            let lane = super::super::lane(boss(&mut w)).unwrap();
            // 길의 한가운데에 세우고 옆으로 비켜선다.
            let (mid, out) = (lane.at(0.5), (lane.at(0.5) - lane.center).normalize());
            put(&mut w, 0, mid + out * 2.6);
            w.players[0].as_mut().unwrap().facing = -out;
            if post {
                cast(&mut w, 0, Element::Earth);
                assert!(w.level.floor_mut().spells.pillar.is_some());
            }
            put(&mut w, 0, mid + out * 5.0);
            assert_eq!(until(&mut w, 100, |w| boss(w).dazed > 0), post);
            (0..2).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.level.floor_mut().spells.pillar.is_none());
        }
    }

    /// 바깥 땅이 없어도 안쪽 언덕에서 덩굴로 돌단에 오른다.
    #[test]
    fn vines_reach_every_deck_from_the_inner_hill() {
        for turn in DECKS {
            let mut w = duel_in(Place::Garden, &[1], 6, act::DRIFT);
            let c = center(boss(&mut w));
            put(&mut w, 1, c + spot(turn, 8.0));
            w.players[1].as_mut().unwrap().facing = spot(turn, 1.0);
            cast(&mut w, 1, Element::Earth);
            assert!(w.level.floor_mut().spells.vine.is_some(), "{turn}");
            for _ in 0..180 {
                let p = w.players[1].as_mut().unwrap();
                p.invulnerable = 100;
                let to = (c + spot(turn, DECK[0]) - p.pos).with_y(0.0).clamp_length_max(1.0);
                let camera = &w.cameras[1];
                let stick = Vec2::new(to.dot(camera.right()), to.dot(camera.heading));
                boss(&mut w).act(act::DRIFT);
                w.step([Input::IDLE, Input { stick, ..Input::IDLE }]);
            }
            assert!(w.players[1].as_ref().unwrap().pos.y > DECK[1], "{turn} {}", w.players[1].as_ref().unwrap().pos - c);
        }
    }

    /// 자동 입력끼리 붙인 싸움. (걸린 초, 쓴 스킬의 수)
    fn fight(who: &[usize], skills: bool) -> (u32, usize) {
        let mut w = arena(Place::Roof, 0, who);
        if !skills {
            w.party.skills.retain(|s| ELEMENTS.iter().all(|e| e.skill() != *s));
        }
        let start = w.tick;
        let mut casts = 0;
        while boss(&mut w).hp > 0.0 {
            assert!(w.tick - start < 60 * 300, "{who:?} {skills}");
            w.step([w.bot(0), w.bot(1)]);
            casts += w.notices.iter().filter(|n| n.tick == w.tick && matches!(n.event, Event::Cast(_))).count();
        }
        ((w.tick - start) / 60, casts)
    }

    /// 스킬을 하나도 배우지 않아도 방울과 점프만으로 이기고, 배웠으면 더 빨리 이긴다.
    #[test]
    fn skills_help_but_are_never_needed() {
        for who in [&[0][..], &[1], &[0, 1]] {
            let (bare, helped) = (fight(who, false), fight(who, true));
            println!("{who:?}: 방울만 {}초, 스킬 {}초({}번)", bare.0, helped.0, helped.1);
            assert!(bare.1 == 0 && helped.1 > 0);
        }
    }
}
