//! 볕뉘의 싸움. 한 사람이 넷의 연장을 혼자 든다. 옛 옥좌(`throne`)의 동작과 단계의 짜임 위에, 이름과 차례표와 그렝이에게서 빌린 턱과 몸을 옮기는 법을 새로 얹는다.
//! 볕뉘는 날지 않는다. 땅을 걷거나, 탑의 거중기에서 내린 줄에 매달려 있다.

use glam::Vec3;

use super::{stage, tale};
use crate::boss::{Arena, Beat, Boss};
use crate::castle::Place;
use crate::heart::NOTICE;
use crate::keep::tale::call;
use crate::rpg::Event;
use crate::story::{Scene, Speaker};
use crate::throne::{GLINT, GLINT_AT};
use crate::{World, heart};

/// 동작의 새 이름. 번호와 규칙은 `throne::act`의 것이다.
pub mod act {
    use crate::throne::act;
    pub use crate::throne::act::{BLOW, BLOW_AT, CHANGE, CUT, CUT_AT, DRIFT, FLIT, RAISE, SLASH, SWAP};
    /// 너새의 부채로 그은 바람과 회오리.
    pub const FAN: u32 = act::GUST;
    pub const WHIRL: u32 = act::WHIRL;
    /// 줄에 매달려 건너며 회 덩이를 떨군다. 줄을 잡고 건너편으로 가 긋는다.
    pub const SWING: u32 = act::SOAR;
    pub const ROPE: u32 = act::CLOAK;
    /// 당목의 망치와, 종추를 매단 사슬.
    pub const MAUL: u32 = act::HAMMER;
    pub const CHAIN: u32 = act::WIND;
    /// 반짝의 유리와 창틀.
    pub const GLINT: u32 = act::MIRROR;
    pub const PANE: u32 = act::BLOOM;
    /// 그렝이의 먹줄과 턱.
    pub const LINES: u32 = act::ARIA;
    pub const SILL: u32 = act::SILL;
    /// 쇳덩이를 쳐 물결을 보낸다. 바람개비와 유리를 양쪽에 세운다.
    pub const TOLL: u32 = act::RAINBOW;
    pub const PAIR: u32 = act::GUARD;
}

/// 한 틱에 걷는 거리와, 줄에서 내려오는 빠르기.
const WALK: f32 = 0.06;
const LOWER: f32 = 0.09;
/// 줄을 타고 한 번에 건너는 가장 먼 거리와, 그 활꼴이 가장 높은 데.
const SPAN: f32 = 18.0;
const ARC: f32 = 2.6;
/// 다음 자리로 건널 때 그 마루보다 이만큼 높이 매달려 모서리를 넘는다.
const OVER: f32 = 3.2;
/// 바람개비와 유리 가운데 하나만 멎은 동안을 모두 더해 이만큼이면 짝이 쉬는 것으로 보고, 멎은 것이 혼자일 때만큼 버틴다.
const PATIENT: u32 = 180;
const ALONE: u32 = 600;

/// 연장을 바닥에 대는 데까지의 거리.
pub const REACH: f32 = 1.9;
/// 유리에 금이 그어진 뒤 빛이 뻗기까지의 틱. `throne`의 것과 같다.
const FLASH: u32 = 54;
/// 이 싸움의 첫 알림 번호.
const CUE: u8 = 72;

/// 이긴 뒤 구르던 등이 지팡이로 돌아오기까지의 틱. 그 뒤로는 덮개를 씌운다.
pub const BACK: u32 = 110;

/// 싸움이 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {
    guarded: bool,
    beaten: bool,
    /// 바람개비와 유리 가운데 하나만 멎어 있은 틱.
    alone: u32,
}

/// 줄에 매달린 높이(m). 땅을 디디면 0이다.
pub fn hung(b: &Boss) -> f32 {
    (b.pos.y - b.home.y).max(0.0)
}

/// 줄을 타는 동작인지.
fn swings(act: u32) -> bool {
    matches!(act, act::SWING | act::ROPE | act::MAUL)
}

/// 단계마다의 묶음. 연장을 꺼내는 차례는 오른 층의 차례다: 부채, 망치, 유리, 곱자.
#[rustfmt::skip]
pub(crate) const PHASES: [&[Beat]; 10] = {
    use act::*;
    [
        &[&[(WHIRL, 3), (FAN, 2)], &[(SWING, 3), (FAN, 2)], &[(FAN, 3), (WHIRL, 2)], &[(SWING, 3), (WHIRL, 2)], &[(FAN, 3), (WHIRL, 3)]],
        &[&[(ROPE, 3), (FAN, 1)], &[(SWING, 3), (WHIRL, 2)], &[(ROPE, 3), (WHIRL, 2)], &[(FAN, 3), (WHIRL, 2)], &[(SWING, 3), (FAN, 2)]],
        &[&[(ROPE, 3), (WHIRL, 2), (FAN, 1)], &[(SWING, 3), (FAN, 3)], &[(FAN, 3), (WHIRL, 3)], &[(SWING, 3), (WHIRL, 2), (FAN, 1)]],
        // 망치와 사슬.
        &[&[(MAUL, 2), (FAN, 3)], &[(CHAIN, 2), (WHIRL, 2)], &[(MAUL, 3), (WHIRL, 2)], &[(ROPE, 3), (FAN, 2)], &[(MAUL, 3), (CHAIN, 1)], &[(ROPE, 3), (WHIRL, 2)]],
        &[&[(CHAIN, 3), (FAN, 1)], &[(MAUL, 3), (CHAIN, 2)], &[(ROPE, 3), (WHIRL, 3), (FAN, 1)], &[(CHAIN, 3), (FAN, 3)], &[(MAUL, 3), (WHIRL, 2)]],
        &[&[(MAUL, 3), (CHAIN, 1), (FAN, 1)], &[(ROPE, 3), (CHAIN, 2)], &[(MAUL, 3), (CHAIN, 2), (WHIRL, 1)], &[(CHAIN, 3), (FAN, 3)], &[(ROPE, 3), (FAN, 1)]],
        // 유리.
        &[&[(GLINT, 2), (PANE, 1)], &[(PANE, 3), (FAN, 2)], &[(ROPE, 3), (GLINT, 2)], &[(SWING, 3), (PANE, 2)], &[(GLINT, 3), (WHIRL, 2)], &[(PANE, 3), (GLINT, 2)]],
        // 곱자.
        &[&[(SILL, 2), (LINES, 3)], &[(SWING, 3), (GLINT, 2)], &[(PANE, 3), (LINES, 1)], &[(ROPE, 3), (GLINT, 2), (SILL, 1)], &[(GLINT, 3), (PANE, 3)]],
        // 모두 한꺼번에 든다.
        &[&[(PAIR, 2), (FAN, 1)], &[(TOLL, 3), (GLINT, 1)], &[(MAUL, 3), (LINES, 1)], &[(ROPE, 3), (PANE, 2)], &[(SWING, 3), (SILL, 2)], &[(LINES, 3), (FAN, 2)]],
        &[&[(PAIR, 2), (WHIRL, 1)], &[(TOLL, 3), (LINES, 1)], &[(MAUL, 3), (CHAIN, 2), (SILL, 1)], &[(ROPE, 3), (GLINT, 1)], &[(SWING, 3), (TOLL, 1)], &[(LINES, 3), (FAN, 1)]],
    ]
};

/// 한 틱의 공격. 옛 옥좌의 것을 새 단계표로 부르고, 떠다니던 몸은 걷거나 줄을 타게 한다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    if b.act == act::CHANGE {
        return cross(b, a);
    }
    let (was, act, since) = (b.pos, b.act, b.ticks % act::FLIT);
    crate::throne::attack(b, a, &PHASES);
    if b.dazed > 0 || act == act::SWING && b.act == act {
        return;
    }
    if act == act::ROPE && since < act::SWAP {
        if since == 1 {
            // 너무 먼 데는 한 번에 건너지 않는다.
            b.mark = was.move_towards(b.mark, SPAN).with_y(b.home.y);
        }
        if since > 0 {
            let left = (act::SWAP - since) as f32;
            b.pos = was.lerp(b.mark, 1.0 / left).with_y(b.home.y + ARC * (std::f32::consts::PI * left / act::SWAP as f32).sin());
        }
        return;
    }
    if swings(act) && b.act == act {
        return;
    }
    if act > act::DRIFT && b.ticks == 1 {
        // 사슬의 말뚝은 한가운데 서고, 먹줄과 쇳덩이는 앞자리에 놓인다.
        b.mark = if act == act::CHAIN { Vec3::ZERO } else { was + b.facing * REACH }.with_y(b.home.y);
    }
    // 줄에서 다 내려온 다음에 걷고, 연장을 쓰는 동안에는 선다.
    let walks = was.y < b.home.y + 0.01 && matches!(act, act::DRIFT | act::PAIR);
    let step = if walks { (b.pos - was).with_y(0.0).clamp_length_max(WALK) } else { Vec3::ZERO };
    b.pos = (was + step).with_y(was.y + (b.home.y - was.y).clamp(-LOWER, LOWER));
}

/// 줄에 매달려 다음 자리로 먼저 건너가 기다린다. 마루보다 높이 오른 다음에 건너고, 내려서기 전에는 싸우지 않는다.
fn cross(b: &mut Boss, a: &mut Arena) {
    let goal = Vec3::Y * b.home.y;
    let far = (b.pos - goal).with_y(0.0).length();
    if b.ticks == 1 {
        b.shield = 100;
    }
    b.shield = b.shield.max(5);
    let high = b.home.y + if far > 1.0 { OVER } else { 0.0 };
    b.pos.y += (high - b.pos.y).clamp(-LOWER, 0.16);
    if b.pos.y > b.home.y + OVER * 0.6 {
        b.pos = b.pos.move_towards(goal.with_y(b.pos.y), (far * 0.04).clamp(0.05, 0.5));
    } else if far <= 2.0 {
        b.pos = b.pos.move_towards(goal.with_y(b.pos.y), WALK);
    }
    b.face(a.nearest(b.pos));
    heart::taunt(b, a);
    if (b.ticks > 95 && a.gathered() || b.ticks > heart::AWAIT) && b.pos.distance(goal) < 0.1 {
        b.act(act::DRIFT);
    }
}

pub(crate) fn step(w: &mut World) {
    let solo = w.solo();
    let pair: Vec<Vec3> = w.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos).collect();
    let floor = w.level.floor_mut();
    let Some(b) = &mut floor.boss else { return };
    let (moving, fighting, phase) = (b.act == act::CHANGE, b.awake && b.hp > 0.0, b.phase);
    if fighting && b.ticks == 1 && !matches!(b.act, act::CHANGE | act::DRIFT) && stage::BELOW.contains(&phase) {
        // 짝이 한 단 아래로 떨어져 혼자 남은 사람에게는 살살 한다.
        let out = pair.iter().filter(|p| p.y < b.home.y - 3.0).count();
        if out == 1 && pair.len() == 2 {
            b.level = 1;
        }
    }
    let works = &mut floor.steeple.duel;
    let mut cues = vec![];
    // 둘이 다 멎으면 두 줄이 함께 당겨져 등이 떨어진다.
    let caught = fighting && works.guarded && !b.guard && b.dazed > 0;
    // 등이 줄 끝에서 구르는 동안에는 `Boss::chain`에 떨어진 자리가 있다. 등에는 맞는 판정이 없다.
    b.chain = if caught { Some(b.pos) } else { b.chain.filter(|_| fighting && b.dazed > 0) };
    works.guarded = fighting && b.guard;
    if caught {
        cues.push((7, b.pos));
    }
    let guards = || floor.props.iter().filter(|p| p.kind.guards());
    if guards().count() < 2 {
        works.alone = 0;
    } else if !solo && guards().filter(|p| p.down > 0).count() == 1 {
        works.alone += 1;
    }
    if works.alone == PATIENT {
        works.alone += 1;
        floor.props.iter_mut().filter(|p| p.kind.guards() && p.down > 0).for_each(|p| p.down = p.down.max(ALONE));
    }
    if fighting && b.dazed == 0 && (phase > 0 || !moving) {
        cues.extend(sounds(b.act, b.level, b.ticks, true).map(|n| (n, b.pos)));
        cues.extend(b.over.iter().filter_map(|o| Some((sounds(o.act, o.level, o.ticks, false)?, b.pos))));
    }
    cues.extend(crate::keep::duel::raise(w, act::SILL, moving).into_iter().map(|(_, at)| (5, at)));
    for (n, at) in cues {
        w.notify(Event::Cue(CUE + n), at);
    }
    if fighting && let Some((_, lines)) = tale::TURNS.iter().find(|t| t.0 == phase) {
        call(w, lines);
    }
    if caught {
        call(w, tale::CAUGHT);
    }
    after(w);
}

/// 이긴 뒤의 볕뉘: 줄에서 내려서고, 등을 돌려받고, 덮개를 씌운다. 말하는 동안에는 규칙이 멈추므로 대화도 틱마다 부른다.
/// `Boss::ticks`가 그 일의 시각이다. 둘째 말에 등이 돌아오고, 마지막 말에 덮개를 씌운다.
pub(crate) fn after(w: &mut World) {
    let friend = w.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos).last();
    let most = match w.talk.as_ref().filter(|t| t.scene == Scene::Won(Place::Steeple)) {
        Some(t) if t.at() == 0 => 0,
        Some(t) if t.at() == 1 || t.line().who != Speaker::Byeotnwi => BACK,
        _ => u32::MAX,
    };
    let Some(floor) = &mut w.level.floor else { return };
    let Some(b) = floor.boss.as_mut().filter(|b| b.kind == Place::Steeple && b.hp <= 0.0) else { return };
    if !std::mem::replace(&mut floor.steeple.duel.beaten, true) {
        b.act(act::DRIFT);
    }
    b.ticks = (b.ticks + 1).min(most.max(b.ticks));
    b.prev_pos = b.pos;
    b.pos.y = b.pos.y.min((b.pos.y - 0.12).max(b.home.y));
    // 매듭이 줄을 던져 등을 돌려준다. 혼자면 남은 사람이 한다.
    b.mark = friend.unwrap_or(b.mark);
}

/// 동작이 이 틱에 내는 소리. `body`는 겹친 것이 아니라 몸으로 하는 동작인지다.
fn sounds(act: u32, level: u32, t: u32, body: bool) -> Option<u8> {
    // 되풀이하는 동작이 `first`부터 `every`마다 `count`번 내는 때.
    let at = |first: u32, every: u32, count: u32| t.checked_sub(first).is_some_and(|t| t.is_multiple_of(every) && t / every < count);
    let n = match act {
        act::FAN => at(act::CUT_AT, act::CUT, level).then_some(0),
        act::WHIRL => at(24, 1, 1).then_some(0),
        act::SWING => at(1, 1, 1).then_some(1),
        act::ROPE => at(1, act::FLIT, level).then_some(1).or(at(act::SLASH, act::FLIT, level).then_some(0)),
        act::CHANGE => at(1, 1, 1).then_some(1),
        act::MAUL => at(1, act::BLOW, level).then_some(1).or(at(act::BLOW_AT, act::BLOW, level).then_some(2)),
        act::CHAIN => at(1, 1, 1).then_some(3),
        act::GLINT => at(GLINT_AT + FLASH, GLINT, level).then_some(4),
        act::PANE => at(12, 1, 1).then_some(4),
        act::LINES => at(1 + NOTICE, 80 - 6 * level, level + 1).then_some(5),
        act::TOLL => at(1 + NOTICE, 100 - 8 * level, level + 1).then_some(6),
        _ => None,
    };
    // 줄을 타는 것은 몸뿐이다.
    n.filter(|&n| n != 1 || body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::boss::PropKind;
    use crate::boss::tests::{field, follows_the_curve, staged};
    use crate::boss::tests::{carry, spot};
    use crate::steeple::tests::{ALL, CAMPS, places, wake};

    #[test]
    fn the_ten_phases_follow_the_curve() {
        follows_the_curve(&PHASES, crate::throne::weight, 40);
    }

    /// 앞의 층에서 받은 차례대로 연장을 꺼낸다.
    #[test]
    fn the_tools_come_in_the_order_of_the_floors() {
        let first = |tools: &[u32]| PHASES.iter().position(|p| p.iter().any(|b| b.iter().any(|a| tools.contains(&a.0)))).unwrap();
        assert_eq!([&[act::FAN, act::WHIRL][..], &[act::MAUL, act::CHAIN], &[act::GLINT, act::PANE], &[act::LINES, act::SILL], &[act::PAIR, act::TOLL]].map(first), [0, 3, 6, 7, 8]);
    }

    /// 겹친 공격에도 늘 빠져나갈 길이 있다.
    #[test]
    fn leaves_a_way_out() {
        crate::boss::tests::leaves_a_way_out(Place::Steeple, crate::throne::rams);
    }

    /// 혼자든 둘이든 봇이 이기고, 지붕의 들창까지 가 층을 끝낸다. 턱은 그가 꺼낸 뒤에 솟는다.
    /// 그동안 볕뉘는 땅을 디디거나 줄에 매달려 있고, 자리를 건너뛰거나 싸우는 자리를 벗어나거나 멎지 않는다.
    #[test]
    fn beaten_by_anyone() {
        for players in ALL {
            let mut w = wake(players, CAMPS - 1, 0.0);
            let (mut sills, mut still) = (0, 0);
            while w.finished.is_none() {
                w.step([w.bot(0), w.bot(1)]);
                let b = w.level.floor_mut().boss.clone().unwrap();
                if b.awake && b.hp > 0.0 {
                    still = if b.act == act::DRIFT && b.dazed == 0 { still + 1 } else { 0 };
                    let lands = b.dazed > 0 || b.act == act::DRIFT || b.ticks < 30;
                    assert!(hung(&b) < 0.01 || lands || b.act == act::CHANGE || swings(b.act), "{} {} {}", b.act, b.ticks, hung(&b));
                    assert!(b.pos.distance(b.prev_pos) < 1.0 && still < 300, "{} {} {}", b.act, b.ticks, b.pos - b.prev_pos);
                    assert!(b.act == act::CHANGE || b.pos.y > b.home.y - 0.01 && field(&w).holds(b.pos - Vec3::Y * hung(&b)), "{} {}", b.act, b.pos - field(&w).mid);
                }
                sills = sills.max(w.level.floor_mut().fort.duel.sills.iter().flatten().count());
                assert!(w.time() < 60 * 600, "{players:?} {:?} {:?}", w.level.floor_mut().boss.as_ref().map(|b| (b.hp, b.phase, b.act)), places(&w));
            }
            println!("{players:?} {}초, 떨어짐 {}, 턱 {sills}", w.time() / 60, w.falls);
            assert!(sills > 0 && w.party.cleared.contains(&Place::Steeple), "{players:?}");
        }
    }

    /// 등은 둘이 다 멎어야 떨어진다. 둘이 같이 멈추거나, 짝이 쉬면 하나를 붙들고 조금 기다렸다가 다른 것을 멈춘다.
    #[test]
    fn the_lamp_falls_only_when_both_are_stopped() {
        for (who, gap) in [(&[0][..], 300), (&[0, 1], 60), (&[0, 1], 560)] {
            let mut w = staged(Place::Steeple, 8, (act::PAIR, 1), who);
            let wait = |w: &mut World, ticks: u32| (0..ticks).for_each(|_| w.step([Input::IDLE; 2]));
            let stop = |w: &mut World, kind: PropKind| {
                let at = w.level.floor_mut().props.iter().find(|p| p.kind == kind).unwrap().pos;
                (0..5).for_each(|_| {
                    w.shoot_prop(at, 0.3, 10.0, None, 0);
                });
            };
            let dropped = |w: &World| w.level.floor.as_ref().unwrap().boss.as_ref().unwrap().chain.is_some();
            wait(&mut w, 50);
            stop(&mut w, PropKind::Pinwheel);
            if gap > PATIENT {
                // 풀려서 다시 돌면 한 번 더 멈춘다.
                wait(&mut w, gap / 2);
                stop(&mut w, PropKind::Pinwheel);
                wait(&mut w, gap / 2);
            } else {
                wait(&mut w, gap);
            }
            assert!(!dropped(&w), "{who:?}");
            stop(&mut w, PropKind::Mirror);
            wait(&mut w, 2);
            assert!(dropped(&w), "{who:?} {gap}");
            wait(&mut w, 260);
            assert!(!dropped(&w));
        }
    }

    fn her(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    /// 줄에 매달려 있을 때 져도 땅에 내려서고, 마지막 말을 할 때에야 덮개를 씌운다. 말을 건너뛰어도 씌운다.
    #[test]
    fn she_comes_down_and_covers_the_lamp() {
        for (act, t) in [(act::SWING, 200), (act::MAUL, 40), (act::ROPE, 20), (act::PAIR, 60)] {
            for skip in [false, true] {
                let mut w = staged(Place::Steeple, 9, (act, 1), &[0, 1]);
                (0..t).for_each(|_| w.step([Input::IDLE; 2]));
                let b = her(&mut w);
                assert!(hung(b) > 1.0 || act == act::PAIR, "{act}");
                (b.hp, b.shield, b.guard) = (1.0, 0, false);
                let at = b.pos;
                w.story = true;
                w.strike_boss(1e6, None, at);
                (0..60).for_each(|_| w.step([Input::IDLE; 2]));
                assert!(w.talk.is_some() && hung(her(&mut w)) == 0.0 && her(&mut w).ticks == 0, "{act}");
                for n in 0..3000 {
                    let press = n > 60 && n % 2 == 0;
                    w.step([Input { dash: skip && press, jump: !skip && press, ..Input::IDLE }, Input::IDLE]);
                    if let Some(t) = &w.talk {
                        assert!(w.level.floor.as_ref().unwrap().boss.as_ref().unwrap().ticks <= BACK || t.at() == 4, "{act}");
                    }
                }
                assert!(w.talk.is_none() && her(&mut w).ticks > BACK && hung(her(&mut w)) == 0.0, "{act}");
            }
        }
    }

    /// 줄을 타다 맞으면 내려와 비틀거리고, 망치는 보인 자리에 내려와 박힌다.
    #[test]
    fn hanging_ends_in_a_chance() {
        let mut w = staged(Place::Steeple, 0, (act::SWING, 1), &[0]);
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
        for _ in 0..9 {
            let at = her(&mut w).pos;
            w.strike_boss(10.0, None, at);
        }
        assert!(her(&mut w).dazed > 100);
        let mut w = staged(Place::Steeple, 3, (act::MAUL, 3), &[0, 1]);
        let ends = [Vec3::new(-10.0, 0.5, -4.5), Vec3::new(10.0, 0.5, 4.5)].map(|at| spot(&w, at));
        let mut blows = 0;
        while her(&mut w).dazed == 0 {
            w.players.iter_mut().flatten().zip(ends).for_each(|(p, at)| p.pos = at);
            w.step([Input::IDLE; 2]);
            let b = her(&mut w);
            if b.act == act::MAUL && b.ticks % act::BLOW == act::BLOW_AT {
                assert!((b.pos - b.mark).with_y(0.0).length() < 0.01 && hung(b) < 0.01);
                blows += 1;
            }
        }
        assert_eq!(blows, 3);
    }

    /// 틈을 한 번도 만들지 못해도 평타만으로 이긴다.
    #[test]
    fn plain_shots_win() {
        let mut w = staged(Place::Steeple, 0, (act::DRIFT, 1), &[0]);
        for tick in 0..60 * 600 {
            w.step([Input::IDLE; 2]);
            w.players[0].as_mut().unwrap().invulnerable = 100;
            carry(&mut w);
            let at = her(&mut w).pos;
            if tick % 40 == 0 {
                w.strike_boss(10.0, None, at);
            }
            if her(&mut w).hp <= 0.0 {
                return;
            }
        }
        panic!("이기지 못했다");
    }

    /// 솟은 턱 곁 어디에 서 있든 어느 쪽으로나 뛰어 빠져나온다.
    #[test]
    fn sills_trap_nobody() {
        for from in [Vec3::ZERO, Vec3::new(9.0, 0.0, 9.0), Vec3::new(-12.0, 0.0, 3.0)] {
            for n in 0..8 {
                let mut w = staged(Place::Steeple, 7, (act::SILL, 3), &[0]);
                let mut feet = spot(&w, from + Vec3::Y * 0.5);
                let mut best = 0f32;
                for t in 0..260 {
                    let p = w.players[0].as_mut().unwrap();
                    if t < 130 {
                        // 턱이 다 솟을 때까지 그 자리에 선다.
                        p.pos = feet;
                    } else if t == 130 {
                        feet = p.pos;
                    }
                    best = best.max((p.pos - feet).with_y(0.0).length());
                    let go = glam::Vec2::from_angle(n as f32 * std::f32::consts::FRAC_PI_4);
                    w.step([if t < 130 { Input::IDLE } else { Input { stick: go, jump: t % 30 < 12, ..Input::IDLE } }, Input::IDLE]);
                }
                assert!(best > 4.0, "{from} {n} {best}");
            }
        }
    }

    /// 둘 다 쓰러지거나, 하나가 떠나거나, 짝이 가만히 서 있어도 싸움은 끝까지 간다. 떨어진 등은 남지 않는다.
    #[test]
    fn goes_on_after_a_fall() {
        for (case, phase, play) in [(0, 8, (act::PAIR, 1)), (1, 4, (act::MAUL, 2)), (2, 8, (act::PAIR, 1)), (3, 6, (act::GLINT, 2)), (4, 2, (act::ROPE, 2))] {
            let mut w = staged(Place::Steeple, phase, play, &[0, 1]);
            w.players.iter_mut().flatten().for_each(|p| p.invulnerable = 0);
            (0..90).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            match case {
                0 | 1 => w.heroes.iter_mut().for_each(|h| h.hp = 0.0),
                2 => w.leave(0),
                3 => w.leave(1),
                _ => {}
            }
            // 몸보다 한 틱 늦게 지워진다.
            let mut lag = 0;
            while w.finished.is_none() {
                let idle = case == 4;
                w.step([w.bot(0), if idle { Input::IDLE } else { w.bot(1) }]);
                let b = w.level.floor.as_ref().unwrap().boss.as_ref().unwrap();
                lag = if b.chain.is_some() && b.dazed == 0 { lag + 1 } else { 0 };
                assert!(lag < 2, "{case} {} {} {}", b.dazed, b.hp, b.awake);
                assert!(w.time() < 60 * 900, "{case} {:?} {:?}", (b.hp, b.phase, b.act), places(&w));
            }
            println!("{case} {}초, 쓰러짐 {}", w.time() / 60, w.faints);
        }
    }
}
