//! 볕뉘의 싸움. 한 사람이 넷의 연장을 혼자 든다. 옛 옥좌(`throne`)의 동작과 단계의 짜임 위에, 이름과 차례표와 그렝이에게서 빌린 턱만 새로 얹는다.

use super::tale;
use crate::World;
use crate::boss::{Arena, Beat, Boss};
use crate::keep::tale::call;

/// 동작의 새 이름. 번호와 규칙은 `throne::act`의 것이다.
pub mod act {
    use crate::throne::act;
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

/// 싸움이 기억하는 것.
#[derive(Clone, Default, Debug)]
pub struct Works {}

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

/// 한 틱의 공격. 옛 옥좌의 것을 새 단계표로 부른다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    crate::throne::attack(b, a, &PHASES);
}

pub(crate) fn step(w: &mut World) {
    let Some(b) = w.level.floor.as_ref().and_then(|f| f.boss.as_ref()) else { return };
    let (moving, fighting, phase) = (b.act == crate::throne::act::CHANGE, b.awake && b.hp > 0.0, b.phase);
    let held = fighting && b.dazed > 0 && !b.guard && w.level.floor.as_ref().is_some_and(|f| f.props.iter().filter(|p| p.kind.guards()).count() == 2);
    // shortcut: 턱이 솟는 그림과 소리는 아직 알리지 않는다, 싸움을 짓는 갈래가 돌려준 자리에 72번부터의 알림을 단다
    crate::keep::duel::raise(w, act::SILL, moving);
    if fighting && let Some((_, lines)) = tale::TURNS.iter().find(|t| t.0 == phase) {
        call(w, lines);
    }
    if held {
        call(w, tale::CAUGHT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::tests::follows_the_curve;
    use crate::castle::Place;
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
    #[test]
    fn beaten_by_anyone() {
        for players in ALL {
            let mut w = wake(players, CAMPS - 1, 0.0);
            let mut sills = 0;
            while w.finished.is_none() {
                w.step([w.bot(0), w.bot(1)]);
                sills = sills.max(w.level.floor_mut().fort.duel.sills.iter().flatten().count());
                assert!(w.time() < 60 * 600, "{players:?} {:?} {:?}", w.level.floor_mut().boss.as_ref().map(|b| (b.hp, b.phase, b.act)), places(&w));
            }
            println!("{players:?} {}초, 떨어짐 {}, 턱 {sills}", w.time() / 60, w.falls);
            assert!(sills > 0 && w.party.cleared.contains(&Place::Steeple), "{players:?}");
        }
    }
}
