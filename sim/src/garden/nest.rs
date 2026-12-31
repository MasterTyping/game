//! 너새의 싸움. 팔랑의 언덕과 동작에 규칙 하나를 얹는다: 너새를 흔들면 손에 쥔 그물 줄이 늘어지고, 늘어진 줄은 바람을 타고 올라가 끊는다.
//!
//! 줄의 상태는 물건 목록의 매듭(`PropKind::Plate`)이 전부다. 없으면 팽팽하고, `hp`가 0이면 끊긴 줄이다.

use std::f32::consts::FRAC_PI_2;

use glam::Vec3;

use super::hill::{self, DECK, DECKS, DRAFT, LOST, spot};
use super::{BALE_HP, BODY, LAST_SEED, act};
use crate::boss::{Arena, Beat, Boss, HazardKind, PropKind, Touch};
use crate::castle::Place;
use crate::level::{Level, Look};
use crate::rooms::Bot;
use crate::roof::SPANS;
use crate::{Input, World};

/// 무대가 놓이는 방과 그 번호.
pub const SPAN: [f32; 2] = SPANS[ROOM];
pub const ROOM: usize = 5;
/// 탑 속의 계단을 다 올라 나오는 자리. 바깥 지붕의 서쪽 끝이다.
pub(crate) const START: Vec3 = Vec3::new(SPAN[0] + 4.6, 0.0, 0.0);
/// 문턱에서 걸어 올라오는 거리와, 맨 위 디딤돌이 있는 자리, 디딤돌의 기울기. `ridge.py`의 `stair`와 같아야 한다.
pub(crate) const RISE: f32 = 4.2;
const STEP: [f32; 2] = [SPAN[0] + 3.4, 0.62];
/// 가운데에 선 권양대의 돌 밑동의 높이. 그 위의 틀은 속이 트였다.
pub const DRUM: f32 = 1.7;

/// 떨어지는 뭉치와 거기서 남는 더미, 낱장의 크기. 그림도 이것으로 가려낸다.
pub const HEAP: f32 = 1.11;
pub const STACK: f32 = 0.95;
pub const TILE: f32 = 0.88;
pub(crate) const STACK_HP: f32 = BALE_HP;

/// 줄이 지나는 바퀴의 높이와, 난간 밖까지 뻗은 팔 끝의 거리와 높이.
pub const WHEEL: f32 = 13.4;
pub const ARM: [f32; 2] = [26.2, 12.5];
/// 처진 줄의 높이와, 몸이 닿아 끊기는 매듭의 크기.
pub const SLACK: f32 = 7.4;
pub const KNOT: f32 = 0.9;
/// 줄이 늘어져 있는 틱. 혼자면 더미를 보낸 사람이 바람기둥까지 가야 한다.
const SAG: u32 = 300;
const SOLO_SAG: u32 = 480;
/// 줄이 끊겨 나동그라져 있는 틱. 일어나면 끊긴 줄을 다시 건다.
pub const CUT: u32 = 200;
/// 줄이 끊겨 나동그라졌음을 알리는 `Boss::level`. 이 싸움의 동작은 2까지만 쓴다.
pub const FELL: u32 = 3;
/// 줄이 다 처지는 틱과, 다시 팽팽해지는 틱. 이때는 아직 높아서 끊기지 않는다.
pub const FALL: u32 = 14;
pub const TIGHTEN: u32 = 20;
/// 바람 부채의 날개가 내려앉는 쪽(라디안). 돌단의 다리와 바람기둥을 비킨 틈이고, 탑에 접혀 서도 서로 겹치지 않는다.
const SAILS: [f32; 4] = [-0.6, 0.5, 2.05, 4.15];
/// 팔랑의 씨앗보다 기와가 손을 늦게 떠나는 틱. 그림자가 생겨 떨어질 때까지는 같다.
pub(crate) const LATE: u32 = 12;
/// 자동 입력이 더미를 쏘러 가는 거리.
const NEAR: f32 = 9.0;

// 임시: 2~10단계는 보쌈(`BUNDLE`)이 생길 때까지 그 자리를 기와 던지기로 채워 둔다.
pub(crate) const PHASES: [&[Beat]; 10] = [
    &[&[(act::SEEDS, 1)]],
    &[&[(act::SEEDS, 1)]],
    &[&[(act::SWOOP, 1)]],
    &[&[(act::BOMBER, 1)], &[(act::SEEDS, 1)]],
    &[&[(act::GALE, 1)], &[(act::BOMBER, 1)]],
    &[&[(act::SWOOP, 2)], &[(act::GALE, 1)]],
    &[&[(act::BOMBER, 1), (act::SEEDS, 1)], &[(act::SWOOP, 2)]],
    &[&[(act::GALE, 1), (act::SEEDS, 2)], &[(act::BOMBER, 2)]],
    &[&[(act::GALE, 1), (act::SEEDS, 1)], &[(act::SWOOP, 2), (act::SEEDS, 2)]],
    &[&[(act::ACE, 1), (act::SEEDS, 1)], &[(act::GALE, 1), (act::SEEDS, 2)]],
];

pub fn level() -> Level {
    Level::of(Place::Roof)
}

/// 층의 마지막 방으로 무대를 놓는다. 앞의 방들이 놓은 것은 건드리지 않는다.
pub(crate) fn build(l: &mut Level) {
    let (blocks, anchors, fruits, reveals) = (l.blocks.len(), l.anchors.len(), l.fruits.len(), l.floor_mut().reveals.len());
    hill::build(l, SPAN[0], BODY);
    l.casting(ROOM);
    l.anchors.truncate(anchors);
    l.fruits.truncate(fruits);
    // `Roof`에서는 반높이가 25를 넘는 보이지 않는 벽이 카메라를 막는다.
    for b in l.blocks[blocks..].iter_mut().filter(|b| b.look == Look::Unseen && b.half.y > 25.0) {
        (b.half.y, b.center.y) = (24.0, 18.0);
    }
    let floor = l.floor_mut();
    floor.reveals.truncate(reveals);
    // 켤 것이 없는 무리라 늘 켜져 있다. 이기고 등롱의 상을 읽으면 층이 끝난다.
    floor.last = Some(usize::MAX);
    // 이긴 뒤에도 바깥 지붕은 되살아나지 않는다.
    floor.stage.rest = 9;
    // 부벽의 다리가 땅까지 내려가므로 날개는 돌지 않고 틈에 내려앉는다.
    for (n, p) in floor.stage.pieces.iter_mut().filter(|p| p.phases.start > 0).enumerate() {
        (p.turn, p.angle) = (0.0, SAILS[n] - n as f32 * FRAC_PI_2);
    }
    if let Some(b) = &mut floor.boss {
        b.kind = Place::Roof;
    }
}

/// 사람들이 너새의 무대에 있는지. 앞의 다섯 방에서는 너새가 잠들어 있고 방의 장치가 돈다.
pub fn here(w: &World) -> bool {
    w.place() == Place::Roof && w.room() == Some(ROOM)
}

/// 층계의 `p`에 선 발이 지붕보다 낮은 만큼.
pub(crate) fn below(p: Vec3) -> f32 {
    (STEP[0] - p.x).max(0.0) * STEP[1]
}

/// 바람기둥 셋의 밑동.
pub fn columns(center: Vec3) -> [Vec3; 3] {
    DECKS.map(|turn| center + spot(turn + DRAFT, DECK[0]))
}

/// 팔랑처럼 움직이되 씨앗 대신 기와를 던진다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    // 일어났으니 끊긴 줄을 다시 건다.
    a.props.retain(|p| p.kind != PropKind::Plate || p.hp > 0.0);
    super::attack(b, a);
    for h in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Rock && h.ticks == 0) {
        h.size = if h.size == LAST_SEED { HEAP } else { TILE };
    }
}

/// 비틀거리면 줄 셋이 바람기둥 속으로 처진다. 끊긴 줄은 일어나 `attack`을 할 때까지 남아 있어, 그 때문에 넘어진 동안에는 또 늘어지지 않는다.
pub(crate) fn slump(b: &mut Boss, a: &mut Arena) {
    super::slump(b, a);
    if a.count(PropKind::Plate) == 0 {
        // 끊긴 줄이 없으니 새로 흔들린 것이다. 앞서 넘어진 표시가 남아 있으면 선 채로 휘청이지 않는다.
        b.level = b.level.min(FELL - 1);
        let life = if a.solo { SOLO_SAG } else { SAG };
        for foot in columns(hill::center(b)) {
            a.prop(PropKind::Plate, foot + Vec3::Y * SLACK, KNOT, 1.0, life);
        }
    }
}

/// 처진 줄은 몸이 닿으면 끊긴다. 되감으려고 당기던 너새는 제 힘에 나동그라진다.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    if a.props[n].kind != PropKind::Plate {
        return super::touch(b, a, n, how, who);
    }
    let cut = a.props.iter().any(|p| p.kind == PropKind::Plate && p.hp <= 0.0);
    let high = a.props[n].ticks < FALL || a.props[n].life - a.props[n].ticks < TIGHTEN;
    if cut || high || matches!(how, Touch::Bubble(..) | Touch::Pound) {
        return false;
    }
    for (k, p) in a.props.iter_mut().enumerate().filter(|(_, p)| p.kind == PropKind::Plate) {
        if k == n {
            // 그림이 끊긴 때부터 세게 다시 센다.
            (p.hp, p.life, p.ticks) = (0.0, u32::MAX, 0);
        } else {
            p.life = p.life.min(p.ticks + TIGHTEN);
        }
    }
    // 이 차례라야 `super::slump`가 막 쓰러진 것으로 보고 틈을 줄이지 않는다.
    b.act(act::DRIFT);
    b.level = FELL;
    b.daze(CUT);
    false
}

/// 자동 입력이 싸우며 할 일. 한 사람은 더미를 돌려주고 다른 사람은 바람을 타고 줄을 끊는다. 혼자면 둘 다 한다.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    if let Some(way) = super::aid(w, i, boss) {
        return Some(way);
    }
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let near = |kind: PropKind| {
        let things = floor.props.iter().filter(move |q| q.kind == kind && q.flung.is_none()).map(|q| q.pos);
        things.min_by(|a, b| a.distance(p.pos).total_cmp(&b.distance(p.pos)))
    };
    let cut = floor.props.iter().any(|q| q.kind == PropKind::Plate && q.hp <= 0.0);
    // 바깥 지붕이 떨어진 뒤에는 바람기둥이 땅 밖이라 건너뛰지 않고 쏘기만 한다.
    if (i == 1 || w.solo()) && !cut && boss.phase < LOST && let Some(knot) = near(PropKind::Plate) {
        return Some((knot, false));
    }
    if (i == 0 || w.solo()) && boss.dazed == 0 {
        return near(PropKind::Bale).filter(|at| at.distance(p.pos) < NEAR).map(|at| (at, true));
    }
    None
}

/// 싸우기 전에는 가운데로 다가가고, 이긴 뒤에는 그 자리에서 층이 끝나기를 기다린다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    if floor.boss.as_ref().is_some_and(|b| b.hp <= 0.0) {
        return Input::IDLE;
    }
    Bot::new(w, i, p).walk(p.pos.with_x(SPAN[0].midpoint(SPAN[1])))
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use glam::Vec2;

    use super::*;
    use crate::boss::Prop;
    use crate::boss::tests::{arena, leaves_a_way_out};
    use crate::rpg::{ELEMENTS, Element, Event, Skill};
    use crate::roof::{ridge, tests::wake};
    use crate::{RADIUS, State};

    /// `phase`단계에서 너새가 막 `act`를 시작한 싸움. 사람들은 다치지 않는다.
    fn duel(who: &[usize], phase: u32, act: u32) -> World {
        let mut w = arena(Place::Roof, 0, who);
        let c = hill::center(boss(&mut w));
        w.level.floor_mut().stage.phase = phase;
        who.iter().for_each(|&i| put(&mut w, i, c + Vec3::new(-10.0, 0.0, 8.0 + 2.0 * i as f32)));
        w.step([Input::IDLE; 2]);
        let b = boss(&mut w);
        (b.phase, b.hp, b.shield, b.beat) = (phase, b.max * (0.96 - phase as f32 / 10.0), 0, 1);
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
        (p.ground, p.spell_wait, p.invulnerable) = (Some(Vec3::Y), 0, 10000);
    }

    fn knots(w: &World) -> Vec<&Prop> {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == PropKind::Plate).collect()
    }

    fn stack(w: &mut World, at: Vec3) {
        w.level.floor_mut().props.push(Prop::new(PropKind::Bale, at + Vec3::Y * STACK, STACK, STACK_HP, 720));
    }

    fn gust(w: &mut World) {
        w.players[0].as_mut().unwrap().spell_wait = 0;
        w.step([Input::IDLE; 2]);
        w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
    }

    /// 무엇으로든 비틀거리면 줄 셋이 늘어진다.
    #[test]
    fn every_daze_slackens_the_ropes() {
        type Shake = fn(&mut World);
        let shakes: [(&str, u32, Shake); 5] = [
            ("돌풍으로 돌려준 더미", act::DRIFT, |w| {
                let at = w.players[0].as_ref().unwrap().pos.with_y(0.0) + Vec3::X * 3.0;
                stack(w, at);
                gust(w);
            }),
            ("네 방으로 돌려준 더미", act::DRIFT, |w| {
                let at = w.players[0].as_ref().unwrap().pos.with_y(0.0) + Vec3::X * 4.0;
                stack(w, at);
                (0..4).for_each(|_| assert!(w.shoot_prop(at + Vec3::Y, 0.2, 10.0, None, 0)));
            }),
            ("되돌린 기와", act::DRIFT, |w| {
                let at = w.players[0].as_ref().unwrap().pos.with_y(0.0) + Vec3::X * 4.0;
                let rock = |size| crate::boss::Hazard { kind: HazardKind::Rock, pos: at, prev_pos: at, vel: Vec3::ZERO, size, grow: 0.0, ticks: 1, life: 10, way: Vec3::ZERO, turn: 0.0, wait: 0, reach: 1.0 };
                w.level.floor_mut().hazards.push(rock(TILE));
                gust(w);
            }),
            ("쏘아 떨어뜨림", act::BOMBER, |w| {
                (0..60).for_each(|_| w.step([Input::IDLE; 2]));
                let b = boss(w);
                assert!(b.grip > 0.0);
                let (at, power) = (b.pos, b.grip_max * 2.0);
                w.strike_boss(power, None, at);
            }),
            ("덮침", act::DRIFT, |w| {
                let at = boss(w).pos;
                w.topple(at);
            }),
        ];
        for (name, act, shake) in shakes {
            let mut w = duel(&[0, 1], 4, act);
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(knots(&w).is_empty(), "{name}: 흔들기 전에는 팽팽하다");
            shake(&mut w);
            let sagged = (0..90).any(|_| {
                w.step([Input::IDLE; 2]);
                knots(&w).len() == 3
            });
            assert!(sagged, "{name}");
            assert!(boss(&mut w).dazed <= 80, "{name}: 줄을 끊지 않은 틈은 짧다");
            assert!((0..SAG + 1).any(|_| { w.step([Input::IDLE; 2]); knots(&w).is_empty() }), "{name}: 다시 팽팽해진다");
        }
    }

    /// 떨어지는 뭉치만 더미로 남고, 네 방이면 돌아간다.
    #[test]
    fn only_the_heap_stays() {
        let mut w = duel(&[0], 0, act::SEEDS);
        let (mut heaps, mut tiles) = (0, 0);
        for _ in 0..200 {
            w.step([Input::IDLE; 2]);
            for h in w.level.floor_mut().hazards.iter().filter(|h| h.kind == HazardKind::Rock && h.ticks == 1) {
                heaps += u32::from(h.size == HEAP);
                tiles += u32::from(h.size == TILE);
            }
        }
        assert_eq!((heaps, tiles), (1, 2));
        let props = &w.level.floor_mut().props;
        assert_eq!(props.iter().map(|p| (p.kind, p.size)).collect::<Vec<_>>(), [(PropKind::Bale, STACK)]);
    }

    /// 너새의 기와는 팔랑의 씨앗보다 늦게 손을 떠나고 동작도 그만큼 늦게 끝난다. 그림자가 생겨 떨어질 때까지는 같다.
    #[test]
    fn tiles_leave_her_hand_later_than_seeds() {
        for (place, level, first, end) in [(Place::Roof, 1, 22, 138), (Place::Roof, 2, 22, 182), (Place::Garden, 1, 10, 126), (Place::Garden, 2, 10, 170)] {
            let mut w = arena(place, 0, &[0]);
            let c = hill::center(boss(&mut w));
            put(&mut w, 0, c + spot(3.6, 18.0));
            w.step([Input::IDLE; 2]);
            let b = boss(&mut w);
            b.act(act::SEEDS);
            (b.shield, b.level) = (0, level);
            let (mut rocks, mut thrown, mut landed, mut last) = (0, vec![], vec![], 0);
            for t in 1..=first + 44 * level + 82 {
                w.step([Input::IDLE; 2]);
                let now = w.level.floor_mut().hazards.iter().filter(|h| h.kind == HazardKind::Rock).count();
                match now.cmp(&rocks) {
                    Ordering::Greater => thrown.push(t),
                    Ordering::Less => landed.push(t),
                    Ordering::Equal => {}
                }
                rocks = now;
                if boss(&mut w).act == act::SEEDS && last + 1 == t {
                    last = t;
                }
            }
            let throws: Vec<u32> = (0..level * 2 + 1).map(|n| first + 22 * n).collect();
            assert_eq!((&thrown, last), (&throws, end), "{place:?} {level}");
            assert_eq!(landed, throws.iter().map(|t| t + 82).collect::<Vec<_>>(), "{place:?} {level}");
        }
    }

    #[test]
    fn cutting_a_rope_opens_her_once() {
        let mut w = duel(&[0, 1], 0, act::DRIFT);
        w.step([Input::IDLE; 2]);
        let at = boss(&mut w).pos;
        w.topple(at);
        w.step([Input::IDLE; 2]);
        let knot = knots(&w)[1].pos;
        // 방울과 밑에서 친 내려찍기로는 끊기지 않는다.
        assert!(!w.shoot_prop(knot, 0.5, 100.0, None, 0));
        w.pound_props(knot, 1.0, 0);
        assert!(knots(&w).iter().all(|k| k.hp > 0.0));
        // 떨어지는 중에는 닿아도 끊기지 않고, 다 처지면 끊긴다.
        while knots(&w)[1].ticks + 1 < FALL {
            put(&mut w, 1, knot - Vec3::Y * RADIUS);
            w.step([Input::IDLE; 2]);
            assert!(knots(&w).iter().all(|k| k.hp > 0.0));
        }
        put(&mut w, 1, knot - Vec3::Y * RADIUS);
        w.step([Input::IDLE; 2]);
        let home = hill::center(boss(&mut w)) + Vec3::new(-10.0, 0.0, 8.0);
        put(&mut w, 1, home);
        assert_eq!(knots(&w).iter().filter(|k| k.hp <= 0.0).count(), 1);
        let (mut open, mut again) = (0, 0);
        for t in 0..CUT + 60 {
            open += u32::from(boss(&mut w).dazed > 0);
            again += u32::from(t > TIGHTEN && knots(&w).iter().any(|k| k.hp > 0.0));
            // 나머지 둘이 되감기는 동안 닿아도 틈이 늘지 않는다.
            if t == 5 {
                let other = knots(&w).iter().find(|k| k.hp > 0.0).unwrap().pos;
                put(&mut w, 0, other - Vec3::Y * RADIUS);
            }
            if t == 7 {
                put(&mut w, 0, home);
            }
            w.step([Input::IDLE; 2]);
        }
        assert!((CUT - 5..=CUT + 1).contains(&open) && again == 0, "{open} {again}");
        assert!(knots(&w).is_empty());
    }

    /// 어디서 끊겨도 지붕 위로 내려앉는다. 끊긴 표시는 다음 흔들림에 지워진다.
    #[test]
    fn a_cut_anywhere_lays_her_on_the_roof() {
        for up in [-0.7, 0.0, 2.6, 6.2] {
            let mut w = duel(&[0, 1], 4, act::DRIFT);
            let at = boss(&mut w).pos;
            w.topple(at);
            (0..=FALL).for_each(|_| w.step([Input::IDLE; 2]));
            let b = boss(&mut w);
            b.pos.y = b.home.y + up;
            let knot = knots(&w)[1].pos;
            put(&mut w, 1, knot - Vec3::Y * RADIUS);
            w.step([Input::IDLE; 2]);
            assert_eq!(w.notices.iter().filter(|n| n.event == Event::Snapped).count(), 1, "{up}");
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            let b = boss(&mut w);
            assert!((b.pos.y - b.home.y).abs() < 1e-3 && b.dazed > 0, "{up}: {}", b.pos.y - b.home.y);
            assert_eq!(boss(&mut w).level, FELL);
            w.level.floor_mut().props.clear();
            boss(&mut w).daze(70);
            w.step([Input::IDLE; 2]);
            assert!(boss(&mut w).level < FELL && knots(&w).len() == 3);
        }
    }

    /// 끊긴 줄은 틈이 길어져도 그 틈이 끝날 때까지 남고, 단계가 바뀌어 틈이 짧아지면 함께 걷혀 다음 흔들림에 또 처진다.
    #[test]
    fn a_cut_rope_lasts_as_long_as_the_opening() {
        for cross in [false, true] {
            let mut w = duel(&[0, 1], 0, act::DRIFT);
            let at = boss(&mut w).pos;
            w.topple(at);
            (0..=FALL).for_each(|_| w.step([Input::IDLE; 2]));
            let knot = knots(&w)[1].pos;
            put(&mut w, 1, knot - Vec3::Y * RADIUS);
            w.step([Input::IDLE; 2]);
            assert_eq!(boss(&mut w).dazed, CUT);
            let home = hill::center(boss(&mut w)) + Vec3::new(-10.0, 0.0, 8.0);
            put(&mut w, 1, home);
            let mut open = 0;
            while boss(&mut w).dazed > 0 {
                if cross && open == 30 {
                    let b = boss(&mut w);
                    b.hp = b.max * 0.9;
                }
                // 막바지에 더미를 맞아 틈이 늘어난다.
                if !cross && open == CUT - 10 {
                    boss(&mut w).daze(70);
                }
                w.step([Input::IDLE; 2]);
                open += 1;
                assert!(open < TIGHTEN + 2 || knots(&w).iter().all(|k| k.hp <= 0.0), "{cross} {open}: 같은 틈에 또 처졌다");
            }
            assert!(if cross { open < 80 } else { open > CUT + 40 }, "{cross} {open}");
            w.step([Input::IDLE; 2]);
            assert!(knots(&w).is_empty(), "{cross}: 일어나면 다시 건다");
            boss(&mut w).daze(70);
            w.step([Input::IDLE; 2]);
            assert_eq!(knots(&w).iter().filter(|k| k.hp > 0.0).count(), 3, "{cross}");
        }
    }

    /// 내려앉은 날개는 돌단의 다리와 바람기둥에 걸리지 않는다.
    #[test]
    fn sails_land_clear_of_the_decks() {
        let mut w = duel(&[0], LOST, act::DRIFT);
        (0..400).for_each(|_| w.step([Input::IDLE; 2]));
        let c = hill::center(boss(&mut w));
        let stage = &w.level.floor.as_ref().unwrap().stage;
        let sails: Vec<_> = stage.pieces.iter().filter(|p| p.phases.start > 0).flat_map(|p| p.boxes(&w.level)).collect();
        assert_eq!(sails.len(), 4);
        for b in sails {
            let gap = |at: Vec3| {
                let to = b.rot.inverse() * (at - b.center);
                (to.abs() - b.half).max(Vec3::ZERO).with_y(0.0).length()
            };
            assert!(columns(c).into_iter().all(|at| gap(at) > 1.9) && DECKS.iter().all(|&t| gap(c + spot(t, DECK[0])) > DECK[2] * 1.42), "{}", b.center - c);
        }
    }

    /// 바깥 지붕이 있든 없든, 가장 먼 데서 떠난 사람도 스킬 없이 바람을 타고 줄이 되감기기 전에 끊는다.
    #[test]
    fn anyone_reaches_every_column_in_time() {
        for (phase, who, n) in [0, 5].into_iter().flat_map(|p| [0, 1].into_iter().flat_map(move |i| (0..3).map(move |n| (p, i, n)))) {
            let mut w = duel(&[0, 1], phase, act::DRIFT);
            w.party.skills.retain(|s| ELEMENTS.iter().all(|e| e.skill() != *s));
            let c = hill::center(boss(&mut w));
            if phase >= LOST {
                (0..400).for_each(|_| { boss(&mut w).act(act::DRIFT); w.step([Input::IDLE; 2]) });
            }
            let turn = DECKS[n] + DRAFT;
            put(&mut w, who, c + spot(turn + std::f32::consts::FRAC_PI_3, 10.0));
            put(&mut w, 1 - who, c + spot(turn + 3.0, 8.0));
            let at = boss(&mut w).pos;
            boss(&mut w).shield = 0;
            w.topple(at);
            let mut took = None;
            for t in 0..SAG {
                let p = w.players[who].as_ref().unwrap();
                let goal = columns(c)[n];
                let out = (p.pos - c).with_y(0.0).length();
                // 안쪽 지붕에서는 기둥 앞까지 돌아가서 곧장 건너뛴다.
                let front = (p.pos - c).with_y(0.0).normalize().dot(spot(turn, 1.0)) > 0.99;
                let to = if front { goal } else { w.level.floor.as_ref().unwrap().stage.circle(p.pos, c + spot(turn, 12.0), 2.0) };
                let to = ((to - p.pos).with_y(0.0) * 0.8).clamp_length_max(1.0);
                let jump = phase >= LOST && front && (13.6..18.0).contains(&out);
                let camera = &w.cameras[who];
                let mut inputs = [Input::IDLE; 2];
                inputs[who] = Input { stick: Vec2::new(to.dot(camera.right()), to.dot(camera.heading)), jump, ..Input::IDLE };
                w.step(inputs);
                if knots(&w).iter().any(|k| k.hp <= 0.0) {
                    took = Some(t);
                    break;
                }
            }
            let p = w.players[who].as_ref().unwrap();
            println!("{}단계 {}P {n}번 기둥: {took:?}틱", phase + 1, who + 1);
            assert!(took.is_some() && p.state == State::Active, "{phase} {who} {n}: {}", p.pos - c);
        }
    }

    /// 앞의 다섯 방에서는 너새가 잠들어 있고, 무대에 서면 싸움이 열리며 능력이 갖춰진다.
    #[test]
    fn she_sleeps_until_they_come() {
        for camp in 0..Level::of(Place::Roof).floor_mut().camps.len() - 1 {
            let mut w = wake(0, camp, 0.0, false);
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!here(&w) && !boss(&mut w).awake, "{camp}");
        }
        let w = arena(Place::Roof, 0, &[0]);
        assert!(here(&w) && [Skill::DoubleJump, Skill::Beast, Skill::Wind].iter().all(|s| w.party.skills.contains(s)));
        assert!(w.elements(0).eq([Element::Wind]));
    }

    /// 무대를 놓아도 앞의 방의 것은 그대로다. 마을을 두른 울은 여전히 카메라를 막는 높이다.
    #[test]
    fn the_stage_touches_only_its_own_room() {
        let mut l = Level::of(Place::Roof);
        assert_eq!(l.blocks.iter().filter(|b| b.look == Look::Unseen && b.half.y == 32.0).count(), 24);
        let inside = |p: Vec3| (SPAN[0] - 2.0..SPAN[1] + 2.0).contains(&p.x);
        assert!(l.blocks.iter().filter(|b| inside(b.center)).all(|b| b.look != Look::Unseen || b.half.y < 25.0));
        assert!(!l.anchors.iter().any(|a| inside(a.pos)) && !l.fruits.iter().any(|f| inside(f.pos)));
        let floor = l.floor_mut();
        assert!(floor.winds.iter().filter(|w| inside(w.pos)).count() == 3 && inside(floor.boss.as_ref().unwrap().home));
        assert!(floor.camps.iter().position(|c| inside(*c)) == Some(floor.camps.len() - 1));
        assert!(floor.reveals.iter().all(|r| r.0 != ROOM) && floor.reveals.len() == ROOM);
    }

    /// 마지막 이정표에서 탑의 문을 지나 지붕으로 올라가 이기면 층이 끝난다. 싸우는 동안에는 끝나지 않는다.
    #[test]
    fn the_door_leads_to_her_roof_and_winning_ends_the_floor() {
        std::thread::scope(|all| [&[0][..], &[1], &[0, 1]].into_iter().for_each(|who| drop(all.spawn(move || {
            let mut w = wake(who[0], 13, 0.0, false);
            who[1..].iter().for_each(|&i| w.join(i));
            let mut came = 0;
            while w.finished.is_none() {
                let before = w.room();
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 600, "{who:?}");
                if before != w.room() {
                    came += 1;
                    assert_eq!((before, w.room()), (Some(4), Some(ROOM)), "{who:?}");
                    assert!(w.players.iter().flatten().all(|p| p.active() && p.pos.distance(START) < 2.5), "{who:?}");
                }
                assert!(w.finished.is_none() || boss(&mut w).hp <= 0.0 && w.level.floor.as_ref().unwrap().signed, "{who:?}");
            }
            println!("{who:?} {}초", w.finished.unwrap() / 60);
            assert!(came == 1 && w.level.floor.as_ref().unwrap().camp == Some(14), "{who:?}");
            // 층을 마치면 깬 것으로 남는다.
            while w.place() == Place::Roof {
                w.step([Input::IDLE; 2]);
                assert!(w.tick < 60 * 700);
            }
            assert!(w.party.cleared.contains(&Place::Roof), "{who:?}");
        }))));
    }

    /// 레일에서 내릴 때도, 문으로 들어갈 때도, 층계로 올라설 때도 둘은 겹치지 않는다. 올라서는 동안과 그 뒤에 화면은 두 사람을 가리지 않고 담는다.
    #[test]
    fn they_go_through_the_door_side_by_side_and_in_sight() {
        std::thread::scope(|all| [false, true].into_iter().flat_map(|calm| [&[0][..], &[1], &[0, 1]].map(|who| (calm, who))).for_each(|(calm, who)| drop(all.spawn(move || {
            let mut w = wake(who[0], 13, 0.0, calm);
            who[1..].iter().for_each(|&i| w.join(i));
            let gap = |w: &World| match &w.players {
                [Some(a), Some(b)] => a.pos.distance(b.pos),
                _ => f32::MAX,
            };
            let (mut rode, mut before, mut jump) = (false, 0.0, 0f32);
            while w.room() != Some(ROOM) {
                before = gap(&w);
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 200);
                if rode && w.trip().is_none() && w.room() != Some(ROOM) {
                    assert!(gap(&w) > 0.8, "내려설 때 {}", gap(&w));
                }
                rode = w.trip().is_some();
                if w.room() != Some(ROOM) {
                    jump = jump.max(w.cameras[who[0]].eye().distance(w.prev_cameras[who[0]].eye()));
                }
            }
            println!("{calm} {who:?} 눈이 한 틱에 {jump:.2}m");
            assert!(jump < 1.5, "{calm} {who:?} 화면이 튄다 {jump}");
            assert!(before > 0.9, "들어갈 때 {before}");
            // 보이지 않는 울은 빼고, 층계를 두른 낮은 벽은 `ridge.py`의 자리대로 본다.
            let curb = |x: f32, z: f32, half: [f32; 2]| crate::level::Block { center: Vec3::new(START.x + x, -0.9, z), half: Vec3::new(half[0], 1.5, half[1]), rot: glam::Quat::IDENTITY, look: Look::Prop };
            let walls = [curb(-3.4, 2.35, [2.3, 0.25]), curb(-3.4, -2.35, [2.3, 0.25]), curb(-5.5, 0.0, [0.25, 2.6])];
            let mut hidden = 0;
            for t in 0..200 {
                w.step([Input::IDLE; 2]);
                assert!(gap(&w) > 0.9, "올라설 때 {}", gap(&w));
                let pose = w.cinema(1.0).unwrap_or(w.cameras[who[0]].pose());
                // 막이 걷히기 전에는 아무것도 보이지 않는다.
                if w.curtain().is_some_and(|c| c.ticks <= c.beats.open) {
                    continue;
                }
                for p in w.players.iter().flatten() {
                    let to = p.pos + Vec3::Y * 0.3 - pose.eye;
                    assert!(to.angle_between(pose.target - pose.eye) < 0.7, "{calm} {who:?} {t}: 화면 밖 {}", p.pos);
                    hidden += w.level.blocks.iter().filter(|b| b.solid() && !matches!(b.look, Look::Barrier | Look::Unseen)).chain(&walls).any(|b| b.ray(pose.eye, to).is_some_and(|(far, _)| far < 1.0)) as u32;
                }
            }
            println!("{calm} {who:?} 가린 틱 {hidden}");
            assert!(hidden < 6, "{calm} {who:?} {hidden}");
        }))));
    }

    /// 싸우다 저장하면 그 이정표에서 다시 싸우고, 이긴 뒤에 저장하면 상을 두 번 받지 않고 층이 끝난다.
    #[test]
    fn her_camp_starts_the_fight_again() {
        let load = |w: &World| {
            let mut again = World::new(Level::of(Place::Roof));
            let text = serde_json::to_string(&w.save()).unwrap();
            assert!(again.restore(&serde_json::from_str(&text).unwrap()));
            again.join(0);
            again
        };
        let mut w = arena(Place::Roof, 0, &[0]);
        while boss(&mut w).phase < 2 {
            w.step([w.bot(0), Input::IDLE]);
            assert!(w.tick < 60 * 200);
        }
        let mut w = load(&w);
        assert!(here(&w) && boss(&mut w).hp == boss(&mut w).max && w.level.floor_mut().camp == Some(14));
        while !w.level.floor_mut().signed {
            w.step([w.bot(0), Input::IDLE]);
            assert!(w.time() < 60 * 400);
        }
        assert!(w.finished.is_none());
        let mut w = load(&w);
        let (purse, start) = (w.party.purse, w.tick);
        while w.finished.is_none() {
            w.step([Input::IDLE; 2]);
            assert!(w.tick - start < 60 * 10);
        }
        assert!(here(&w) && w.party.purse == purse && w.level.floor_mut().sign.is_none());
    }

    /// 짝은 레일에서 내려선 뜰에서도, 문을 지나는 동안에도, 싸우는 동안에도, 바깥 지붕이 없어진 뒤에도 함께할 수 있다.
    #[test]
    fn a_partner_may_join_anywhere_on_the_way() {
        type Spot = fn(&mut World) -> bool;
        let spots: [(&str, Spot); 4] = [
            ("내려선 뜰", |w| w.trip().is_none() && w.players.iter().flatten().any(|p| p.pos.distance(ridge::spot(ridge::PORCH[1], 0.0, ridge::PORCH[3])) < 8.0)),
            ("문을 지나는 동안", |w| w.fade.is_some() && here(w)),
            ("싸우는 동안", |w| boss(w).awake),
            ("바깥 지붕이 없어진 뒤", |w| w.level.floor_mut().stage.pieces.iter().filter(|p| p.phases.start == 0).all(|p| p.part >= 1.0)),
        ];
        for (first, (name, ready)) in [0, 1].into_iter().flat_map(|i| spots.map(|s| (i, s))) {
            let mut w = wake(first, 13, 0.0, false);
            while !ready(&mut w) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.tick < 60 * 400, "{name} {first}");
            }
            w.join(1 - first);
            for _ in 0..60 * 5 {
                w.step([w.bot(0), w.bot(1)]);
                w.heroes.iter_mut().for_each(|h| h.hp = h.max_hp());
            }
            let floor = w.level.floor.as_ref().unwrap();
            assert!(w.players.iter().flatten().filter(|p| floor.room(p.pos) == ROOM).count() == 2, "{name} {first} {:?}", w.players.each_ref().map(|p| p.as_ref().map(|p| p.pos)));
        }
    }

    /// 스킬이 없어도 이기고, 걸어 나가지 않아도 층이 끝난다. 바람을 배웠으면 줄도 끊는다.
    #[test]
    fn bots_win_and_the_floor_ends() {
        for (who, wind) in [(&[0][..], true), (&[1], true), (&[0, 1], true), (&[0], false), (&[1], false), (&[0, 1], false)] {
            let mut w = arena(Place::Roof, 0, who);
            if !wind {
                w.party.skills.retain(|s| *s != Skill::Wind);
            }
            let (start, mut cuts, mut was) = (w.tick, 0, 0);
            while boss(&mut w).hp > 0.0 {
                assert!(w.tick - start < 60 * 300, "{who:?} {wind}");
                w.step([w.bot(0), w.bot(1)]);
                let now = knots(&w).iter().filter(|k| k.hp <= 0.0).count();
                cuts += now.saturating_sub(was);
                was = now;
            }
            println!("{who:?} 바람 {wind}: {}초, 줄 {cuts}번", (w.tick - start) / 60);
            assert!(cuts > 0, "{who:?} {wind}");
            let done = w.tick;
            while w.finished.is_none() {
                assert!(w.tick - done < 60 * 30, "{who:?}: 끝나지 않았다");
                w.step([w.bot(0), w.bot(1)]);
            }
            let parts: Vec<f32> = w.level.floor.as_ref().unwrap().stage.pieces.iter().filter(|p| p.phases.start == 0).map(|p| p.part).collect();
            assert_eq!(parts, [1.0; 8]);
        }
    }

    #[test]
    fn the_nest_leaves_a_way_out() {
        leaves_a_way_out(Place::Roof, |b| b.dazed == 0);
    }
}
