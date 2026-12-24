//! 마지막 무대 "무지개 옥좌"와 아리 공주.
//!
//! 아리는 앞의 네 보스에게 준 선물을 모두 되찾아 쓴다. 그래서 여러 동작이 그 보스들의 함수를 부른다.

use glam::Vec3;

use crate::boss::{Arena, Beat, Boss, Layer, Prop, PropKind, Touch};
use crate::camera::View;
use crate::castle::{DEPTH, Floor, HEDGE, Place, WALL_HEIGHT};
use crate::level::{Level, Look};
use crate::rooms::Bot;
use crate::rpg::Element;
use crate::{Input, World, clock, crystal, garden, heart};

mod words;

pub(crate) use words::{BOSS, ENDING, ENTER, WON};

/// 아리 공주의 동작. 그림도 이 번호를 본다. 모습(`Boss::form`)은 0 바람, 1 태엽, 2 수정, 3 무지개다.
pub mod act {
    /// 무기를 바꿔 든다. 이때는 다치지 않는다.
    pub const CHANGE: u32 = 0;
    /// 떠다니며 숨을 고른다.
    pub const DRIFT: u32 = 1;
    /// 팔랑의 바람개비를 휘둘러 회오리를 풀어놓는다.
    pub const WHIRL: u32 = 2;
    /// 바람개비를 낫처럼 그어 바람 칼을 날린다. 세기만큼 되풀이한다.
    pub const GUST: u32 = 3;
    /// 한 번 긋는 데 걸리는 틱과 그중 바람 칼이 나가는 틱.
    pub const CUT: u32 = 70;
    pub const CUT_AT: u32 = 44;
    /// 째깍의 태엽 열쇠를 망치처럼 내리찍어 고리를 퍼뜨린다. 세기만큼 되풀이한다.
    pub const HAMMER: u32 = 4;
    /// 한 번 찍는 데 걸리는 틱과 그중 솟는 틱, 바닥을 치는 틱.
    pub const BLOW: u32 = 80;
    pub const RAISE: u32 = 46;
    pub const BLOW_AT: u32 = 54;
    /// 열쇠를 감아 시곗바늘 빛줄기를 돌린다.
    pub const WIND: u32 = 5;
    /// 반짝의 거울들에서 빛줄기를 쏜다.
    pub const MIRROR: u32 = 6;
    /// 수정 왕관을 빛내 바닥에서 수정이 줄지어 떨어지고 솟게 한다.
    pub const BLOOM: u32 = 7;
    /// 도둑의 망토로 몸을 감추고 반대쪽에서 나타나 벤다. 세기만큼 되풀이한다.
    pub const CLOAK: u32 = 8;
    /// 한 번 사라졌다 베는 틱, 그중 옮겨 가는 틱과 베는 틱. 옮겨 가기 전에는 `Boss::mark`가 나타날 자리고 뒤에는 떠난 자리다.
    pub const FLIT: u32 = 100;
    pub const SWAP: u32 = 40;
    pub const SLASH: u32 = 80;
    /// 노래한다. 일곱 빛깔 음표가 줄지어 밀려오고 한 줄은 비어 있다.
    pub const ARIA: u32 = 9;
    /// 커다란 비눗방울을 타고 날아다닌다. 쏘아 떨어뜨린다.
    pub const SOAR: u32 = 10;
    /// 바람개비와 거울을 세워 스스로를 지킨다.
    pub const GUARD: u32 = 11;
    /// 두 팔을 벌려 무지개를 무대 끝에서 끝으로 굴린다. 물결로 온다.
    pub const RAINBOW: u32 = 12;
}

/// 들어서는 자리와 무대의 서쪽 끝.
pub const PORCH: f32 = 0.0;
pub const ARENA: f32 = 82.0;
pub const SPANS: [[f32; 2]; 2] = [[PORCH, PORCH + 40.0], [ARENA, ARENA + 27.0]];

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Throne, &SPANS, ARENA + 23.0);
    let v = Vec3::new;
    let depth = [-DEPTH, DEPTH];
    // 두 자리 모두 북쪽 벽을 헐어 하늘이 보인다.
    for span in SPANS {
        l.ground(span, depth);
        l.fence(span, depth, [WALL_HEIGHT, WALL_HEIGHT, HEDGE, HEDGE]);
    }
    let [west, east] = SPANS[1];
    l.wall(v(west, WALL_HEIGHT - 0.9, -DEPTH - 1.0), v(east, WALL_HEIGHT, -DEPTH), Look::Prop);
    for (at, big) in [(v(18.0, 0.8, -4.0), true), (v(24.0, 0.8, 4.0), true), (v(ARENA + 4.0, 0.8, 5.5), true), (v(ARENA + 24.0, 0.8, -5.5), true)] {
        l.add_fruit(at, big);
    }
    l.passage([(v(PORCH + 37.6, 0.0, 0.0), Vec3::NEG_X), (v(ARENA + 1.0, 0.0, 0.0), Vec3::X)], None, None);
    l.zone(v(PORCH - 1.0, -20.0, -DEPTH), v(PORCH + 41.0, 60.0, DEPTH), View::behind(Vec3::X));
    // 무지개다리의 옆모습을 먼저 보여 준다.
    l.floor_mut().reveals.push((0, View::fixed(v(-4.0, 7.0, 24.0), v(24.0, 5.0, -6.0))));
    SPANS.into_iter().for_each(|span| l.sides_low(span));
    let floor = l.floor_mut();
    *floor = Floor {
        camps: vec![v(5.0, 0.0, -3.0), v(31.0, 0.0, 3.0)],
        boss: Some(Boss::new(Place::Throne, v(ARENA + 17.0, 1.7, 0.0), 1.3, 5400.0)),
        ..floor.clone()
    };
    l
}

/// 단계마다 도는 동작. 새로 배운 것을 맨 앞에 둔다. 비틀거리게 되는 동작은 단계마다 있고, 잇달아 두지 않는다.
#[rustfmt::skip]
pub(crate) const PHASES: [&[Beat]; 10] = {
    use act::*;
    [
        &[&[(WHIRL, 3), (GUST, 2)], &[(SOAR, 3), (GUST, 2)], &[(GUST, 3), (WHIRL, 2)], &[(SOAR, 3), (WHIRL, 2)], &[(GUST, 3), (WHIRL, 3)]],
        &[&[(CLOAK, 3), (GUST, 1)], &[(SOAR, 3), (WHIRL, 2)], &[(CLOAK, 3), (WHIRL, 2)], &[(GUST, 3), (WHIRL, 2)], &[(SOAR, 3), (GUST, 2)]],
        &[&[(CLOAK, 3), (WHIRL, 2), (GUST, 1)], &[(SOAR, 3), (GUST, 3)], &[(GUST, 3), (WHIRL, 3)], &[(SOAR, 3), (WHIRL, 2), (GUST, 1)]],
        // 태엽 열쇠를 꺼낸다.
        &[&[(HAMMER, 2), (GUST, 3)], &[(WIND, 2), (WHIRL, 2)], &[(HAMMER, 3), (WHIRL, 2)], &[(CLOAK, 3), (GUST, 2)], &[(HAMMER, 3), (WIND, 1)], &[(CLOAK, 3), (WHIRL, 2)]],
        &[&[(WIND, 3), (GUST, 1)], &[(HAMMER, 3), (WIND, 2)], &[(CLOAK, 3), (WHIRL, 3), (GUST, 1)], &[(WIND, 3), (GUST, 3)], &[(HAMMER, 3), (WHIRL, 2)]],
        &[&[(HAMMER, 3), (WIND, 1), (GUST, 1)], &[(CLOAK, 3), (WIND, 2)], &[(HAMMER, 3), (WIND, 2), (WHIRL, 1)], &[(WIND, 3), (GUST, 3)], &[(CLOAK, 3), (GUST, 1)]],
        // 거울과 왕관을 꺼낸다.
        &[&[(MIRROR, 2), (BLOOM, 1)], &[(BLOOM, 3), (GUST, 2)], &[(CLOAK, 3), (MIRROR, 2)], &[(SOAR, 3), (BLOOM, 2)], &[(MIRROR, 3), (WHIRL, 2)], &[(BLOOM, 3), (MIRROR, 2)]],
        &[&[(ARIA, 3), (BLOOM, 2)], &[(SOAR, 3), (MIRROR, 2)], &[(BLOOM, 3), (ARIA, 1)], &[(CLOAK, 3), (MIRROR, 2), (GUST, 1)], &[(MIRROR, 3), (BLOOM, 2)]],
        // 모두 한꺼번에 걸친다.
        &[&[(GUARD, 2), (GUST, 1)], &[(RAINBOW, 3), (MIRROR, 1)], &[(HAMMER, 3), (ARIA, 1)], &[(CLOAK, 3), (BLOOM, 2)], &[(SOAR, 3), (WHIRL, 2)], &[(ARIA, 3), (GUST, 2)]],
        &[&[(GUARD, 2), (WHIRL, 1)], &[(RAINBOW, 3), (ARIA, 1)], &[(HAMMER, 3), (WIND, 2), (GUST, 1)], &[(CLOAK, 3), (MIRROR, 1)], &[(SOAR, 3), (RAINBOW, 1)], &[(ARIA, 3), (GUST, 1)]],
    ]
};

/// 동작 하나가 사람에게 읽고 하게 만드는 일의 무게.
#[cfg(test)]
fn weight(act: u32) -> f32 {
    match act {
        act::GUST => 1.5,
        act::WHIRL | act::HAMMER | act::BLOOM => 2.0,
        act::WIND | act::MIRROR | act::CLOAK => 2.5,
        act::ARIA | act::SOAR | act::RAINBOW => 3.0,
        _ => 4.0,
    }
}

/// 바람개비를 드는 틱. 그 뒤에 회오리가 생긴다.
const LIFT: u32 = 24;
/// `GUST`에서 겨누다가 방향을 굳히는 틱.
pub const AIMED: u32 = 20;
/// 바람 칼이 가는 거리. 바닥에 이만큼 길을 보인다.
const REACH: f32 = 14.0;
/// 열쇠가 바닥에 박혀 비틀거리는 틱.
const STUCK: u32 = 70;
/// 지키거나 나는 동안 더 떠오르는 높이. 그 밑으로 지나다닐 수 있다.
const HIGH: f32 = 2.4;
/// 거울이 빛줄기를 쏘는 주기와 그중 뻗는 틱, 알리는 틱, 사라지는 틱.
pub const GLINT: u32 = 90;
pub const GLINT_AT: u32 = 20;
const GLINT_WAIT: u32 = 54;
const GLINT_LIFE: u32 = 70;
/// 일곱 음표가 오는 줄의 사이.
pub const NOTE_GAP: f32 = 1.8;

/// 모습마다 약점이 바뀐다. 무지개 모습에서는 동작마다 다음 원소로 넘어간다.
pub(crate) fn weakness(b: &Boss) -> Element {
    match b.form() {
        0 => Element::Earth,
        1 => Element::Wind,
        2 => Element::Fire,
        _ => [Element::Fire, Element::Water, Element::Wind, Element::Earth][b.beat.saturating_sub(1) as usize % 4],
    }
}

/// 몸에 부딪치면 다치는 때. 열쇠를 내리찍는 동안뿐이다.
pub fn rams(b: &Boss) -> bool {
    b.act == act::HAMMER && (act::RAISE..act::BLOW_AT + 2).contains(&(b.ticks % act::BLOW))
}

/// `MIRROR`의 거울이 뜨는 자리. 여기서 빛줄기가 나온다.
pub fn mirrors(level: u32) -> impl Iterator<Item = Vec3> {
    [(1.5, -5.8), (25.5, -5.8), (1.5, 5.5), (25.5, 5.5)].into_iter().take(level as usize + 1).map(|(x, z)| Vec3::new(ARENA + x, 0.7, z))
}

/// 비틀거리는 동안에는 하던 공격을 그만두고 바닥으로 내려앉는다. 떠나보낸 회오리와 수정은 그대로 움직인다.
pub(crate) fn slump(b: &mut Boss, a: &mut Arena) {
    garden::linger(a);
    crystal::land(a);
    b.pos.y = b.pos.y.min((b.pos.y - 0.12).max(b.home.y));
    b.fly(0.0);
    b.over.clear();
    if b.act != act::DRIFT {
        b.act(act::DRIFT);
    }
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    garden::linger(a);
    crystal::land(a);
    let high = a.props.iter().any(|p| p.kind.guards());
    if high {
        a.unlock(b, 240);
        if b.dazed > 0 {
            return;
        }
    }
    b.guard = high;
    for l in b.layers() {
        if perform(b, a, l.act, l.level, l.ticks) {
            b.over.retain(|o| o.act != l.act);
        }
    }
    let prey = a.nearest(b.pos);
    let middle = Vec3::new((a.west + a.east) / 2.0, b.home.y + if high { HIGH } else { 0.0 }, -0.5);
    let t = b.ticks;
    if !matches!(b.act, act::GUST | act::HAMMER | act::CLOAK) {
        b.face(prey);
    }
    let done = match b.act {
        act::CHANGE => {
            if t == 1 {
                b.shield = 100;
            }
            b.pos = b.pos.move_towards(middle, 0.1);
            t > 95
        }
        act::DRIFT => {
            // 네 귀퉁이를 돌아 무대를 넓게 쓴다.
            let (x, z) = [(7.0, -3.5), (-6.0, 1.0), (6.0, 0.5), (-7.0, -3.0)][b.beat as usize % 4];
            let bob = 0.25 + (t as f32 * 0.08).sin() * 0.2;
            b.pos = b.pos.move_towards(if high { middle } else { middle + Vec3::new(x, bob, z + 0.5) }, 0.17);
            if t > b.pause() && b.over.is_empty() {
                b.begin(PHASES[b.phase as usize]);
            }
            false
        }
        act::GUST => {
            b.pos = b.pos.move_towards(middle, 0.05);
            let since = t % act::CUT;
            if since < AIMED {
                // 긋기 전에 방향을 굳혀 비켜설 틈을 준다.
                b.face(prey);
            }
            b.mark = b.pos + b.facing * REACH;
            if since == act::CUT_AT {
                a.wave(b.pos + b.facing * 1.5, b.facing * 11.0, b.facing.cross(Vec3::Y) * heart::SLASH_HALF);
            }
            t >= act::CUT * b.level
        }
        act::HAMMER => hammer(b, a),
        act::CLOAK => heart::blink(b, a, prey),
        act::SOAR => {
            if t == 1 {
                b.fly(60.0 + 15.0 * b.level as f32);
            }
            let (sway, dip) = ((t as f32 * 0.022).sin(), (t as f32 * 0.044).sin());
            b.pos = b.pos.move_towards(Vec3::new(middle.x + sway * 9.0, b.home.y + HIGH + dip * 0.6, dip * 3.0), 0.24);
            if t >= 50 && t.is_multiple_of(85 - 10 * b.level) {
                heart::fan(a, b.pos, prey, b.level + 1, 8.5);
            }
            t > 400
        }
        act::GUARD => {
            b.pos = b.pos.move_towards(middle, 0.12);
            if t == 45 && !high {
                // 서로 다른 장치 둘을 함께 멈춰야 한다.
                garden::pinwheel(a, a.west + 3.0);
                crystal::mirror(a, a.east - 3.0);
            }
            if t > 80 && t.is_multiple_of(50) {
                heart::fan(a, b.pos, prey, 3, 8.0);
            }
            t > 90 + 50 * b.level
        }
        _ => {
            b.pos = b.pos.move_towards(middle.with_y(middle.y + 0.8), 0.12);
            perform(b, a, b.act, b.level, t)
        }
    };
    if done {
        b.fly(0.0);
        b.act(act::DRIFT);
    }
}

/// 찍을 자리를 먼저 보이고 그 위로 솟았다가 내리찍는다. 다 찍으면 열쇠가 바닥에 박힌다.
fn hammer(b: &mut Boss, a: &mut Arena) -> bool {
    let (n, since) = (b.ticks / act::BLOW, b.ticks % act::BLOW);
    if b.ticks >= act::BLOW * b.level {
        b.daze(STUCK);
        return true;
    }
    if since == 1 {
        // 둘이면 번갈아 노린다.
        b.mark = a.prey[n as usize % a.prey.len()].with_y(0.0).clamp(Vec3::new(a.west + 2.0, 0.0, -5.0), Vec3::new(a.east - 2.0, 0.0, 5.0));
        b.face(b.mark);
    }
    if since < act::RAISE {
        let top = b.mark.with_y(b.pos.y);
        // 멀리 떨어진 사람을 노려도 다 솟기 전에 그 위에 닿는다. 예고한 자리와 찍는 자리가 늘 같다.
        b.pos = b.pos.move_towards(top, 0.4f32.max(b.pos.distance(top) / (act::RAISE - since) as f32));
        b.pos.y += (b.home.y + HIGH - b.pos.y).clamp(-0.1, 0.1);
    } else {
        b.pos.y = (b.pos.y - HIGH / (act::BLOW_AT - act::RAISE) as f32).max(b.home.y);
    }
    if since == act::BLOW_AT {
        a.ring(b.pos.with_y(0.0), 7.0 + b.level as f32);
    }
    false
}

/// 무대에서 벌어지는 동작을 한 틱 보낸다. 몸의 동작으로도 쓰고 다른 동작에 겹치기도 한다. 끝났으면 `true`.
fn perform(b: &Boss, a: &mut Arena, act: u32, level: u32, t: u32) -> bool {
    let odd = b.beat % 2 == 1;
    match act {
        act::WHIRL => t > LIFT && garden::stage(a, garden::act::TWISTER, t - LIFT, level),
        act::GUST => {
            // 무대 끝에서 번갈아 불어온다.
            let (n, since) = (t / act::CUT, t % act::CUT);
            let (from, way) = if (n % 2 == 1) == odd { (a.west + 0.5, 1.0) } else { (a.east - 0.5, -1.0) };
            let at = Vec3::new(from, 0.0, [-3.5, 0.0, 3.5][(n + b.beat) as usize % 3]);
            let half = Vec3::Z * heart::SLASH_HALF;
            if since == act::CUT_AT - heart::NOTICE {
                heart::line(a, at - half, half * 2.0);
            }
            if since == act::CUT_AT {
                a.wave(at, Vec3::X * way * 10.0, half);
            }
            t >= act::CUT * level
        }
        act::WIND => clock::perform(b, a, Layer { act: clock::act::CHIME, level, ticks: t }),
        act::MIRROR => {
            if t % GLINT == GLINT_AT && t / GLINT < level {
                let at = a.prey[(t / GLINT) as usize % a.prey.len()];
                for from in mirrors(level) {
                    a.beam(from, (at - from).with_y(0.0).normalize_or(Vec3::Z) * (a.east - a.west), 0.0, GLINT_WAIT, GLINT_LIFE);
                }
            }
            t > GLINT * level + 20
        }
        act::BLOOM => {
            if t % 30 == 12 && t / 30 < level {
                // 사람 곁에 기둥을 남긴다. 몸으로 치면 날아가고, 거울의 빛도 막아 준다.
                let aside = heart::turned((b.beat + t / 30) as f32 * 2.4) * 3.5;
                let at = a.nearest(b.pos) + aside;
                a.rock(at.clamp(Vec3::new(a.west + 2.0, 0.0, -5.0), Vec3::new(a.east - 2.0, 0.0, 5.0)), crystal::SEED, 55);
            }
            crystal::cast(b, a, crystal::act::SPEAR, level, t)
        }
        act::ARIA => {
            let every = 80 - 6 * level;
            for n in 0..=level {
                let start = 1 + n * every;
                let (from, way) = if (n % 2 == 1) == odd { (a.west + 0.5, 1.0) } else { (a.east - 0.5, -1.0) };
                // 빈 줄은 한 칸씩 옮겨 가서 따라 걸으면 된다.
                let rest = [1, 2, 3, 4, 5, 4, 3, 2][(n + b.beat) as usize % 8];
                for z in (0..7).filter(|&lane| lane != rest).map(|lane| (lane as f32 - 3.0) * NOTE_GAP) {
                    if t == start {
                        heart::line(a, Vec3::new(from, 0.0, z), Vec3::X * way * 4.0);
                    }
                    if t == start + heart::NOTICE {
                        a.orb(Vec3::new(from, 0.9, z), Vec3::X * way * 8.0, 0.45);
                    }
                }
            }
            t > level * every + heart::NOTICE + 40
        }
        _ => heart::perform(b, a, heart::act::FLOOD, level, t),
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    match a.props[n].kind {
        PropKind::Pinwheel => garden::touch(b, a, n, how, who),
        _ => crystal::touch(b, a, n, how, who),
    }
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    let p = w.players[i].as_ref()?;
    let off = (p.pos - boss.mark).with_y(0.0);
    if boss.act == act::HAMMER && boss.ticks % act::BLOW < act::BLOW_AT + 2 && off.length() < 3.2 {
        // 찍을 자리에서 넓은 쪽으로 비킨다.
        let open = (boss.home - boss.mark).with_y(0.0).normalize_or(Vec3::Z);
        return Some((p.pos + (off.normalize_or(open) + open * 0.5).normalize_or(open) * 4.0, false));
    }
    heart::aid(w, i, boss)
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    let guards = || props.iter().filter(|p| p.kind.guards());
    if guards().next().is_some() {
        return Some(if guards().any(|p| p.down > 0) { "남은 하나도 어서 멈춰라!" } else { "거울과 바람개비를 함께 멈춰라" });
    }
    match b.act {
        _ if b.dazed > 0 => Some("비틀거린다! 지금 몰아쳐라"),
        act::WHIRL => Some("회오리가 가는 길에서 비켜라"),
        act::GUST => Some("바람 칼을 뛰어넘어라"),
        act::HAMMER => Some("열쇠를 피하고 박히면 때려라"),
        act::WIND => Some("도는 시곗바늘을 뛰어넘어라"),
        act::MIRROR => Some("거울 빛이 만나는 곳을 벗어나라"),
        act::BLOOM => Some("수정이 솟지 않는 줄로 피해라"),
        act::CLOAK => Some("사라졌다! 반대쪽을 조심해라"),
        act::ARIA => Some("음표가 없는 줄로 피해라"),
        act::SOAR => Some("방울을 탔다! 쏴서 떨어뜨려라"),
        act::RAINBOW => Some("굴러오는 무지개를 뛰어넘어라"),
        _ => None,
    }
}

/// 할 일 줄에 적을 다음 목표. 무대에서는 없다.
pub(crate) fn goal(w: &World) -> Option<&'static str> {
    (w.room()? == 0).then_some("옥좌로 가는 문으로")
}

pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let b = Bot::new(w, i, p);
    if floor.room(p.pos) > 0 {
        return b.walk(Vec3::new(ARENA + 25.0, 0.0, b.lane));
    }
    // 문은 둘을 함께 옮기므로 한 사람만 누른다.
    if p.ground.is_some() && (i == 0 || w.solo()) && floor.passage(p.pos).is_some() {
        return Input { special: !p.held.special, ..Default::default() };
    }
    b.walk(Vec3::new(PORCH + 36.4, 0.0, b.lane))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DT;
    use crate::boss::HazardKind;
    use crate::boss::tests::{arena, follows_the_curve, leaves_a_way_out};
    use crate::story::Scene;

    fn ari(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    /// `form` 모습의 첫 단계에서 동작 하나를 막 시작한 싸움. 사람은 다치지 않는다.
    fn stage(form: usize, (act, level): (u32, u32), who: &[usize]) -> World {
        let mut w = arena(Place::Throne, 0, who);
        for (i, p) in w.players.iter_mut().enumerate() {
            if let Some(p) = p {
                (p.pos, p.invulnerable) = (Vec3::new(ARENA + 6.0, 0.5, 4.0 - 2.0 * i as f32), 10000);
            }
        }
        w.step([Input::default(); 2]);
        let b = ari(&mut w);
        let phase = [0, 3, 6, 8][form];
        b.hp = b.max * (1.0 - phase as f32 / 10.0);
        (b.phase, b.beat, b.shield) = (phase, 1, 0);
        b.act(act);
        b.level = level;
        w
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([Input::default(); 2]));
    }

    #[test]
    fn throne_follows_the_curve() {
        follows_the_curve(&PHASES, weight, 40);
    }

    /// 앞 단계에 없던 것이 단계마다 처음 두 동작 안에 나온다. 비틀거리게 되는 동작은 단계마다 있고 잇닿지 않는다.
    #[test]
    fn every_phase_brings_something_new_and_a_chance() {
        let falls = |beat: &Beat| matches!(beat[0].0, act::SOAR | act::HAMMER | act::GUARD);
        for (n, beats) in PHASES.iter().enumerate() {
            assert!(beats.iter().any(|b| falls(b)), "{}단계", n + 1);
            assert!((0..beats.len()).all(|i| !(falls(&beats[i]) && falls(&beats[(i + 1) % beats.len()]))), "{}단계", n + 1);
            let acts = |beat: &Beat| beat.iter().map(|a| a.0).collect::<Vec<_>>();
            let before: Vec<_> = if n > 0 { PHASES[n - 1].iter().map(acts).collect() } else { vec![] };
            assert!(beats[..2].iter().any(|beat| !before.contains(&acts(beat))), "{}단계", n + 1);
        }
    }

    #[test]
    fn overlaps_always_leave_a_way_out() {
        leaves_a_way_out(Place::Throne, rams);
    }

    /// 어느 공격이든 생긴 자리나 바닥 줄을 보고 0.5초는 지나야 맞는다.
    #[test]
    fn nothing_hits_within_half_a_second_of_showing() {
        for ((act, level), over) in (act::WHIRL..=act::RAINBOW).flat_map(|a| [1, 2, 3].map(|l| (a, l))).flat_map(|a| [false, true].map(|o| (a, o))) {
            // 몸으로만 하는 동작은 겹치지 않는다. 바람 칼과 망토는 몸짓으로, 망치는 솟는 몸으로 알린다.
            let body = matches!(act, act::GUST | act::HAMMER | act::CLOAK | act::SOAR | act::GUARD);
            if over && body && act != act::GUST {
                continue;
            }
            for x in [1.0, 5.0, 9.0, 13.0, 17.0, 21.0, 26.0] {
                let mut w = stage(2, (act, level), &[0]);
                if over {
                    let b = ari(&mut w);
                    b.act(act::DRIFT);
                    b.over = vec![Layer { act, level, ticks: 0 }];
                }
                let spot = Vec3::new(ARENA + x, 0.5, 1.0);
                let mut told: Vec<Vec3> = vec![];
                for _ in 0..300 {
                    w.players[0].as_mut().unwrap().pos = spot;
                    wait(&mut w, 1);
                    let floor = w.level.floor.as_ref().unwrap();
                    told.extend(floor.hazards.iter().filter(|h| h.wait > h.life).map(|h| h.pos));
                    for h in floor.hazards.iter().filter(|h| h.touches(spot)) {
                        let from = h.pos - h.vel * (h.ticks as f32 * DT);
                        let near = told.iter().any(|t| (t.x - from.x).abs() < 1.0);
                        assert!(h.ticks >= 30 || near || body && !over && matches!(h.kind, HazardKind::Wave | HazardKind::Ring), "{act} {level} {x} {h:?}");
                    }
                }
            }
        }
    }

    /// 음표의 빈 줄에 서면 다치지 않고, 빈 줄은 한 번에 한 칸씩만 옮겨 간다.
    #[test]
    fn a_song_always_leaves_one_lane() {
        for beat in 0..8 {
            let mut w = stage(2, (act::ARIA, 3), &[0]);
            ari(&mut w).beat = beat;
            let mut empty = vec![];
            for t in 1..=240 {
                wait(&mut w, 1);
                let notes: Vec<_> = w.level.floor.as_ref().unwrap().hazards.iter().filter(|h| h.kind == HazardKind::Orb && h.ticks <= 1).map(|h| h.pos.z).collect();
                if !notes.is_empty() && empty.last().is_none_or(|&(at, _)| t > at + 2) {
                    let free: Vec<_> = (0..7).filter(|&n| notes.iter().all(|z| (z - (n as f32 - 3.0) * NOTE_GAP).abs() > 0.1)).collect();
                    assert_eq!((notes.len(), free.len()), (6, 1), "{beat} {t}");
                    empty.push((t, free[0]));
                }
            }
            assert!(empty.len() == 4 && empty.windows(2).all(|e| (e[0].1 - e[1].1 as i32).abs() == 1), "{empty:?}");
        }
    }

    /// 방울은 쏘면 떨어지고 두어도 끝난다. 망치는 끝나면 박혀서 비틀거린다.
    #[test]
    fn flights_and_hammers_end_in_a_chance() {
        let mut w = stage(0, (act::SOAR, 1), &[0]);
        wait(&mut w, 60);
        for _ in 0..9 {
            let at = ari(&mut w).pos;
            w.strike_boss(10.0, None, at);
        }
        assert!(ari(&mut w).dazed > 100);
        wait(&mut w, 2);
        assert!(ari(&mut w).act == act::DRIFT && ari(&mut w).grip == 0.0);

        let mut w = stage(0, (act::SOAR, 1), &[0]);
        wait(&mut w, 402);
        assert!(ari(&mut w).act != act::SOAR && ari(&mut w).grip == 0.0 && ari(&mut w).dazed == 0);

        for level in 1..=3 {
            let mut w = stage(1, (act::HAMMER, level), &[0]);
            let (mut rings, mut last) = (0, ari(&mut w).pos);
            while ari(&mut w).dazed == 0 {
                wait(&mut w, 1);
                rings += w.level.floor.as_ref().unwrap().hazards.iter().filter(|h| h.kind == HazardKind::Ring && h.ticks == 1).count();
                let b = ari(&mut w);
                // 솟고 찍는 몸이 순간이동하지 않는다.
                assert!(b.pos.distance(last) < 0.6 && b.pos.y >= b.home.y - 0.01, "{level} {} {last}", b.pos);
                last = b.pos;
                assert!(b.ticks <= act::BLOW * level);
            }
            assert_eq!(rings, level as usize);
        }
    }

    /// 두 사람이 무대의 양 끝에 있어도 망치는 예고한 자리에 떨어진다.
    #[test]
    fn hammers_land_where_they_were_shown() {
        let ends = [Vec3::new(ARENA + 2.0, 0.5, -4.5), Vec3::new(ARENA + 25.0, 0.5, 4.5)];
        let mut w = stage(1, (act::HAMMER, 3), &[0, 1]);
        let (mut last, mut blows) = (ari(&mut w).pos, 0);
        while ari(&mut w).dazed == 0 {
            for (p, at) in w.players.iter_mut().flatten().zip(ends) {
                p.pos = at;
            }
            wait(&mut w, 1);
            let b = ari(&mut w);
            assert!(b.pos.distance(last) < 0.6, "{} {last}", b.pos);
            last = b.pos;
            if b.act == act::HAMMER && b.ticks % act::BLOW == act::BLOW_AT {
                assert!((b.pos - b.mark).with_y(0.0).length() < 0.01, "{} {}", b.pos, b.mark);
                blows += 1;
            }
        }
        assert_eq!(blows, 3);
    }

    /// 마지막 보호는 서로 다른 장치 둘을 멈춰야 풀린다.
    #[test]
    fn the_guard_needs_both_devices() {
        for who in [&[0][..], &[0, 1]] {
            let mut w = stage(3, (act::GUARD, 1), who);
            wait(&mut w, 50);
            for (n, kind) in [PropKind::Pinwheel, PropKind::Mirror].into_iter().enumerate() {
                assert!(ari(&mut w).guard);
                let at = w.level.floor_mut().props.iter().find(|p| p.kind == kind).unwrap().pos;
                (0..5).for_each(|_| {
                    w.shoot_prop(at, 0.3, 10.0, None, who[n % who.len()]);
                });
            }
            assert!(!ari(&mut w).guard && ari(&mut w).dazed > 0, "{who:?}");
        }
    }

    /// 장치를 하나도 풀지 않고 맞히기만 해도 끝난다. 무지개 모습의 약점은 넷을 모두 돌고, 도움말은 늘 화면에 들어간다.
    #[test]
    fn plain_bubbles_always_win_in_the_end() {
        let mut w = stage(0, (act::DRIFT, 1), &[0]);
        let (mut seen, mut weak) = (std::collections::BTreeSet::new(), vec![]);
        for tick in 0..60 * 600 {
            wait(&mut w, 1);
            w.players[0].as_mut().unwrap().invulnerable = 100;
            let at = ari(&mut w).pos;
            if tick % 40 == 0 {
                w.strike_boss(10.0, None, at);
            }
            let floor = w.level.floor_mut();
            let b = floor.boss.as_ref().unwrap();
            if b.hp <= 0.0 {
                assert!(seen.into_iter().eq(0..10));
                assert_eq!(weak.len(), 4);
                return;
            }
            seen.insert(b.phase);
            if b.form() == 3 && !weak.contains(&b.weakness()) {
                weak.push(b.weakness());
            }
            assert!(b.phase >= 8 || !b.guard);
            assert!(b.hint(&floor.props).is_none_or(|h| h.chars().count() <= 22));
        }
        panic!("이기지 못했다");
    }

    /// 심장을 끝내면 옥좌로, 옥좌를 끝내면 엔딩을 보고 안뜰로 간다.
    #[test]
    fn heart_leads_to_the_throne_and_the_throne_to_the_ending() {
        for who in [&[0][..], &[0, 1]] {
            let mut w = arena(Place::Heart, 9, who);
            w.story = true;
            w.party.cleared = vec![Place::Garden, Place::Clock, Place::Crystal];
            let mut last = vec![];
            for _ in 0..60 * 200 {
                if let Some(b) = &mut w.level.floor_mut().boss && b.awake {
                    b.shield = 0;
                    let at = b.pos;
                    w.strike_boss(1e6, None, at);
                }
                w.step([w.bot(0), w.bot(1)]);
                if last.last() != Some(&w.place()) {
                    last.push(w.place());
                    assert_eq!(w.told.contains(&Scene::Ending), w.place() == Place::Hub, "{last:?}");
                }
                if w.place() == Place::Hub {
                    break;
                }
            }
            assert_eq!(last, [Place::Heart, Place::Throne, Place::Hub], "{who:?}");
            assert_eq!(w.party.cleared[3..], [Place::Heart, Place::Throne]);
        }
    }
}
