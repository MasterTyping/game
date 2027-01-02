//! 마지막 무대 "무지개 옥좌"와 아리 공주.
//!
//! 아리는 앞의 네 보스에게 준 선물을 모두 되찾아 쓴다. 그래서 여러 동작이 그 보스들의 함수를 부른다.

use glam::{Quat, Vec3};

use crate::arena::{Shape, Stage};
use crate::boss::{Arena, Beat, Boss, HazardKind, PropKind, Touch};
use crate::castle::{Door, Floor, Place};
use crate::level::Level;
use crate::rooms::Bot;
use crate::rpg::{Element, Ware};
use crate::{Input, World, clock, crystal, garden, heart};

pub mod ferry;
pub mod listen;
pub mod organ;
pub mod spire;
pub mod steps;
mod words;
pub mod works;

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
    /// 첨탑의 볕뉘가 곱자로 턱을 세운다. 턱은 `keep::duel`이 놓고, 여기서는 그동안 서 있을 뿐이다.
    pub const SILL: u32 = 13;
}

/// 들어서는 자리와 무대의 서쪽 끝.
/// 무대의 자리나 첫 자리가 달라지면 소수점이 달라져 `overlaps_always_leave_a_way_out`에 뛰어넘을 수 있는 드문 겹침이 나타났다 사라진다. 옮기면 그 시험부터 돌린다.
pub const PORCH: f32 = 0.0;
pub const ARENA: f32 = 275.0;
pub const SPANS: [[f32; 2]; 4] = [[PORCH, PORCH + 63.0], [PORCH + 105.0, PORCH + 148.0], [PORCH + 190.0, ARENA - 42.0], [ARENA, ARENA + spire::WIDE]];
/// 공주와 싸우는 방.
pub const SPIRE: usize = 3;

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Throne, &SPANS, spire::EXIT);
    let v = Vec3::new;
    steps::banquet(&mut l);
    organ::build(&mut l);
    listen::build(&mut l);
    spire::build(&mut l, spire::CENTER, Place::Throne, SPIRE);
    l.passage([(steps::DOOR, Vec3::NEG_X), (organ::DOOR, Vec3::X)], None, Some(steps::WALKED));
    l.passage([(organ::TOP, Vec3::NEG_X), (listen::doors()[0], listen::inward(-listen::DOOR))], None, Some(organ::SUNG));
    l.passage([(listen::doors()[1], listen::inward(listen::DOOR)), (spire::DOOR, Vec3::Z)], None, Some(listen::PASSED));
    let floor = l.floor_mut();
    *floor = Floor {
        camps: vec![v(PORCH + 3.5, 0.0, 3.0), v(steps::LAST + 1.6, 0.0, 6.0), organ::DOOR + v(2.2, 0.0, 1.6), organ::CENTER + v(-1.2, organ::HEART, -6.6), organ::CENTER + v(-2.6, organ::CROWN, -2.4), listen::spot(-57.0, listen::UPPER, 0.0), listen::spot(57.0, listen::UPPER, 0.0), spire::DOOR + v(1.0, 0.0, 1.0)],
        doors: vec![Door { to: Place::Shop, pos: v(PORCH + 3.0, 0.0, -6.4), hidden: None }],
        wares: vec![(Ware::Basket, 15), (Ware::Lens, 5), (Ware::Boots, 10), (Ware::Cake, 30)],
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
pub(crate) fn weight(act: u32) -> f32 {
    match act {
        act::GUST | act::SILL => 1.5,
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
/// 일곱 음표가 오는 줄의 사이. 음표는 `Hazard::wait`에 1부터 센 줄을 적어 빛깔을 가린다.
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

/// `MIRROR`의 거울이 뜨는 자리. 여기서 빛줄기가 나온다. 지금 싸우는 자리의 네 귀퉁이다.
pub fn mirrors(stage: &Stage, level: u32) -> impl Iterator<Item = Vec3> {
    let field = stage.field(stage.phase);
    let (mid, rot) = field.map_or((Vec3::ZERO, Quat::IDENTITY), |f| (f.mid, f.rot()));
    glints(field.map(|f| f.shape), level).map(move |at| mid + rot * at)
}

fn glints(shape: Option<Shape>, level: u32) -> impl Iterator<Item = Vec3> {
    let far = match shape {
        Some(Shape::Round { radius, .. } | Shape::Arc { radius, .. }) => Vec3::new(radius * 0.7, 0.7, radius * 0.6),
        Some(Shape::Box(half)) => Vec3::new(half.x - 1.5, 0.7, half.y - 1.2),
        None => Vec3::new(12.0, 0.7, 5.8),
    };
    [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].into_iter().take(level as usize + 1).map(move |(x, z)| far * Vec3::new(x, 1.0, z))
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

/// `phases`의 차례로 싸운다. 첨탑의 볕뉘도 이 몸놀림을 쓴다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena, phases: &[&[Beat]; 10]) {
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
    let middle = Vec3::Y * (b.home.y + if high { HIGH } else { 0.0 });
    let t = b.ticks;
    if !matches!(b.act, act::GUST | act::HAMMER | act::CLOAK) {
        b.face(prey);
    }
    let done = match b.act {
        act::CHANGE => {
            if t == 1 {
                b.shield = 100;
            }
            // 다음 자리로 먼저 올라가 기다리며 놀린다. 다 올라오기 전에는 다치지 않는다.
            b.pos = b.pos.move_towards(middle, (b.pos.distance(middle) * 0.03).clamp(0.1, 1.0));
            b.shield = b.shield.max(5);
            heart::taunt(b, a);
            t > 95 && a.gathered() || t > heart::AWAIT
        }
        act::DRIFT => {
            let bob = 0.25 + (t as f32 * 0.08).sin() * 0.2;
            heart::hover(b, a, prey, middle.y + bob);
            if t > b.pause() && b.over.is_empty() {
                b.begin(phases[b.phase as usize]);
            }
            false
        }
        act::GUST => {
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
            b.pos = b.pos.move_towards(Vec3::new(sway * (a.east * 0.7).min(12.0), b.home.y + HIGH + dip * 0.6, dip * a.stage.deep(0.0) * 0.4), 0.24);
            if t >= 50 && t.is_multiple_of(85 - 10 * b.level) {
                heart::fan(a, b.pos, prey, b.level + 1, 8.5);
            }
            t > 400
        }
        act::GUARD => {
            b.pos = b.pos.move_towards(middle, 0.12);
            if t == 45 && !high {
                // 서로 다른 장치 둘을 함께 멈춰야 한다.
                garden::pinwheel(a, -10.0);
                crystal::mirror(a, 10.0);
            }
            if t > 80 && t.is_multiple_of(50) {
                heart::fan(a, b.pos, prey, 3, 8.0);
            }
            t > 90 + 50 * b.level
        }
        _ => {
            heart::hover(b, a, prey, middle.y + 0.8);
            perform(b, a, b.act, b.level, t)
        }
    };
    if done {
        b.fly(0.0);
        b.act(act::DRIFT);
    }
}

/// 찍을 자리를 먼저 보이고 그 위로 솟았다가 내리찍는다. 다 찍으면 열쇠가 바닥에 박힌다.
pub(crate) fn hammer(b: &mut Boss, a: &mut Arena) -> bool {
    let (n, since) = (b.ticks / act::BLOW, b.ticks % act::BLOW);
    if b.ticks >= act::BLOW * b.level {
        b.daze(STUCK);
        return true;
    }
    if since == 1 {
        // 둘이면 번갈아 노린다.
        b.mark = a.stage.land(a.prey[n as usize % a.prey.len()], 2.0);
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
pub(crate) fn perform(b: &Boss, a: &mut Arena, act: u32, level: u32, t: u32) -> bool {
    let odd = b.beat % 2 == 1;
    match act {
        act::WHIRL => t > LIFT && garden::stage(a, garden::act::TWISTER, t - LIFT, level),
        act::GUST => {
            // 무대 끝에서 번갈아 불어온다.
            let (n, since) = (t / act::CUT, t % act::CUT);
            let (from, way) = if (n % 2 == 1) == odd { (a.west + 0.5, 1.0) } else { (a.east - 0.5, -1.0) };
            // 사람이 선 줄로 온다. 넓은 자리에서는 칼도 넓다.
            let deep = a.stage.deep(0.0);
            let half = Vec3::Z * heart::SLASH_HALF.max(deep * 0.4);
            let at = Vec3::new(from, 0.0, a.prey[n as usize % a.prey.len()].z.clamp(half.z - deep, deep - half.z));
            if since == act::CUT_AT - heart::NOTICE {
                heart::line(a, at - half, half * 2.0);
            }
            if since == act::CUT_AT {
                a.wave(at, Vec3::X * way * 10.0, half);
                heart::cross(a);
            }
            t >= act::CUT * level
        }
        act::WIND => {
            // 째깍의 시곗바늘을 자리의 크기에 맞춘다. 긴 바늘은 땅의 끝까지 닿는다.
            let (mut long, short, life) = clock::HANDS[level as usize - 1];
            // 마주 오는 두 바늘은 축 가까이 선 사람을 가둔다. 같은 쪽으로 돌려 뛰지 않고도 빠져나올 틈을 남긴다.
            long *= 0.8;
            let short = short.abs();
            if t == 1 {
                let deep = a.east.min(18.0) - 1.0;
                a.beam(Vec3::Y * 0.5, Vec3::X * deep, long, clock::HAND_WAIT, life);
                a.beam(Vec3::Y * 0.5, Vec3::NEG_X * deep * 0.55, short, clock::HAND_WAIT, life);
            }
            if let Shape::Box(half) = a.stage.plots[0].shape {
                for h in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Beam && h.turn == long) {
                    let way = h.way.normalize_or(Vec3::X);
                    h.way = way * (half.x - 1.0).min((half.y - 0.2) / way.z.abs().max(1e-3));
                }
            }
            t > life
        }
        act::MIRROR => {
            if t % GLINT == GLINT_AT && t / GLINT < level {
                let at = a.prey[(t / GLINT) as usize % a.prey.len()];
                for from in glints(Some(a.stage.plots[0].shape), level) {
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
                a.rock(a.stage.land(at, 2.0), crystal::SEED, 55);
            }
            spears(b, a, level, t)
        }
        act::ARIA => {
            let every = 80 - 6 * level;
            for n in 0..=level {
                let start = 1 + n * every;
                let (from, way) = if (n % 2 == 1) == odd { (a.west + 0.5, 1.0) } else { (a.east - 0.5, -1.0) };
                // 빈 줄은 한 칸씩 옮겨 가서 따라 걸으면 된다.
                let rest = [1, 2, 3, 4, 5, 4, 3, 2][(n + b.beat) as usize % 8];
                // 넓은 자리에서는 일곱 줄이 되풀이된다.
                let half = ((a.stage.deep(0.0) - 1.0) / NOTE_GAP) as i32;
                for (z, lane) in (-half..=half).map(|n| (n as f32 * NOTE_GAP, (n + 3).rem_euclid(7))).filter(|n| n.1 != rest) {
                    if t == start {
                        heart::line(a, Vec3::new(from, 0.0, z), Vec3::X * way * 4.0);
                    }
                    if t == start + heart::NOTICE {
                        a.orb(Vec3::new(from, 0.9, z), Vec3::X * way * ((a.east - a.west) / 3.4).clamp(8.0, 11.0), 0.45);
                        heart::cross(a);
                        if let Some(h) = a.hazards.last_mut() {
                            h.wait = lane as u32 + 1;
                        }
                    }
                }
            }
            t > level * every + heart::NOTICE + 40
        }
        act::SILL => t > crate::keep::duel::LINED * level + 20,
        _ => heart::perform(b, a, heart::act::FLOOD, level, t),
    }
}

/// 반짝의 수정 창이 한쪽 끝에서 줄지어 솟는다. 비는 줄은 한 칸씩 오가고, 가장 세면 양쪽 끝에서 함께 온다.
fn spears(b: &Boss, a: &mut Arena, level: u32, t: u32) -> bool {
    let every = [17, 15, 13][level as usize - 1];
    let rows = ((a.east - a.west - 3.0) / 2.6) as u32 + 1;
    if t > 10 && (t - 10).is_multiple_of(every) && (t - 10) / every <= rows {
        let row = (t - 10) / every - 1;
        let safe = [0, 1, 2, 3, 2, 1][((row / 2 + b.beat) % 6) as usize];
        let lanes = (a.stage.deep(0.0) * 2.0 / 3.3) as i32;
        for east in [false, true].into_iter().filter(|&east| level == 3 || east != (b.beat % 2 == 1)) {
            let along = 1.8 + row as f32 * 2.6;
            let x = if east { a.east - along } else { a.west + along };
            for lane in (0..lanes).filter(|lane| lane % 4 != safe && (level > 1 || lane % 4 != (safe + 1) % 4)) {
                let at = Vec3::new(x, 0.0, (lane as f32 - (lanes - 1) as f32 / 2.0) * 3.3);
                if a.stage.holds(at, 0.3) {
                    a.beam(at, Vec3::Y * 2.2, 0.0, 50, 68);
                    if let Some(h) = a.hazards.last_mut() {
                        h.size = 0.7;
                    }
                }
            }
        }
    }
    t > 80 + every * rows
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

pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let b = Bot::new(w, i, p);
    if floor.room(p.pos) == SPIRE {
        return match floor.stage.guide(p.pos) {
            Some(at) => crate::boss::travel(w, i, at),
            _ => b.walk(Vec3::new(spire::EXIT + 1.0, 0.0, spire::CENTER.z + b.lane)),
        };
    }
    // 문은 둘을 함께 옮기므로 한 사람만 누른다. 잠긴 문과 들어온 문은 지나친다.
    if p.ground.is_some() && (i == 0 || w.solo()) && floor.passage(p.pos).is_some_and(|(n, side)| side == 0 && floor.passages[n].group.is_none_or(|g| w.level.group_on(g, w.tick))) {
        return Input { special: !p.held.special, ..Default::default() };
    }
    [steps::bot, organ::bot, listen::bot][floor.room(p.pos)](&b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DT;
    use crate::boss::Layer;
    use crate::boss::tests::{arena, carry, follows_the_curve, footing, inside, leaves_a_way_out, spot, staged};
    use crate::story::Scene;

    /// 볕뉘의 무대가 놓인 가운데.
    const HOME: Vec3 = crate::steeple::AXIS[crate::steeple::STAGE];

    fn ari(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn stage(form: usize, beat: (u32, u32), who: &[usize]) -> World {
        staged(Place::Steeple, [0, 3, 6, 8][form], beat, who)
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

    /// 비탈은 뛰지 않고 스틱만 기울여도 어느 줄에서든 끝까지 오른다. 모서리에 턱이 남으면 왜 막혔는지 알 수 없다.
    #[test]
    fn every_ramp_can_be_walked_up() {
        for (from, to, phases) in spire::RAMPS {
            let way = (to - from).with_y(0.0).normalize();
            let hold = |w: &mut World| {
                ari(w).dazed = 100;
                w.level.floor_mut().hazards.clear();
            };
            for (side, speed) in [-2.6f32, -1.3, 0.0, 1.3, 2.6].into_iter().flat_map(|side| [0.3, 0.6, 1.0].map(|speed| (side, speed))) {
                let mut w = staged(Place::Steeple, phases.start, (act::DRIFT, 1), &[0]);
                for _ in 0..200 {
                    hold(&mut w);
                    w.step([Input::default(); 2]);
                }
                let at = HOME + from.lerp(to, 0.5) + way.cross(Vec3::Y) * side + Vec3::Y * 0.8;
                w.players[0].as_mut().unwrap().seat(at, way);
                let past = |w: &World| (w.players[0].as_ref().unwrap().pos - HOME - to).dot(way) > 1.5;
                for _ in 0..600 {
                    hold(&mut w);
                    let c = &w.cameras[0];
                    let stick = glam::Vec2::new(way.dot(c.right()), way.dot(Vec3::Y.cross(c.right()))) * speed;
                    w.step([Input { stick, ..Input::default() }, Input::default()]);
                    if past(&w) {
                        break;
                    }
                }
                let p = w.players[0].as_ref().unwrap();
                assert!(past(&w) && p.active() && p.pos.y > HOME.y + to.y, "{from} 옆 {side} 빠르기 {speed}: {}", p.pos - HOME);
            }
        }
    }

    /// 앞 자리에 그대로 선 사람은 동료가 건너간 뒤 방울이 데려온다. 밑둥의 자리들도 같은 규칙이다.
    #[test]
    fn whoever_stays_behind_is_carried_over() {
        for (place, old) in [(Place::Steeple, HOME + spire::COURT), (Place::Keep, crate::keep::AXIS[crate::keep::FOOT] + heart::isles::SHORE[0])] {
            for who in [&[0, 1][..], &[1]] {
                let mut w = staged(place, 3, (act::DRIFT, 1), who);
                w.players[1].as_mut().unwrap().seat(old + Vec3::Y * 0.5, Vec3::X);
                let there = |w: &World| crate::boss::tests::field(w).holds(w.players[1].as_ref().unwrap().pos);
                let carried = (0..60 * 40).find(|_| {
                    let b = ari(&mut w);
                    (b.dazed, b.shield) = (100, 100);
                    w.level.floor_mut().hazards.clear();
                    w.step([Input::default(); 2]);
                    there(&w) && w.players[1].as_ref().unwrap().ground.is_some()
                });
                let limit = if who.len() == 2 { 560..720 } else { 1160..1320 };
                assert!(carried.is_some_and(|t| limit.contains(&t)), "{place:?} {who:?} {carried:?}");
                assert_eq!(w.falls, 0);
            }
        }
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
            for spot in footing(&stage(2, (act, level), &[0])) {
                let mut w = stage(2, (act, level), &[0]);
                if over {
                    let b = ari(&mut w);
                    b.act(act::DRIFT);
                    b.over = vec![Layer { act, level, ticks: 0 }];
                }
                let mut told: Vec<Vec3> = vec![];
                for _ in 0..300 {
                    w.players[0].as_mut().unwrap().pos = spot;
                    wait(&mut w, 1);
                    let floor = w.level.floor.as_ref().unwrap();
                    told.extend(floor.hazards.iter().filter(|h| h.wait > h.life).map(|h| h.pos));
                    for h in floor.hazards.iter().filter(|h| h.touches(spot)) {
                        let from = h.pos - h.vel * (h.ticks as f32 * DT);
                        let near = told.iter().any(|t| (t.x - from.x).abs() < 1.0);
                        assert!(h.ticks >= 30 || near || body && !over && matches!(h.kind, HazardKind::Wave | HazardKind::Ring), "{act} {level} {spot} {h:?}");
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
                let notes: Vec<_> = w.level.floor.as_ref().unwrap().hazards.iter().filter(|h| h.kind == HazardKind::Orb && h.ticks <= 1).map(|h| (h.wait as i32 - 1, inside(&w, h.pos).z)).collect();
                if !notes.is_empty() && empty.last().is_none_or(|&(at, _)| t > at + 2) {
                    let free: Vec<_> = (0..7).filter(|&n| notes.iter().all(|note| note.0 != n)).collect();
                    // 넓은 자리에서는 일곱 줄이 되풀이되고, 빈 줄은 정말 비어 있다.
                    assert!(free.len() == 1 && notes.len() > 6 && notes.iter().all(|&(n, z)| (n - 3).rem_euclid(7) == (z / NOTE_GAP).round().rem_euclid(7.0) as i32), "{beat} {t} {notes:?}");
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
        let mut w = stage(1, (act::HAMMER, 3), &[0, 1]);
        let ends = [Vec3::new(-10.0, 0.5, -4.5), Vec3::new(10.0, 0.5, 4.5)].map(|at| spot(&w, at));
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

    /// 장치를 하나도 풀지 않고 맞히기만 해도 끝난다. 무지개 모습의 약점은 넷을 모두 돈다.
    #[test]
    fn plain_bubbles_always_win_in_the_end() {
        let mut w = stage(0, (act::DRIFT, 1), &[0]);
        let (mut seen, mut weak) = (std::collections::BTreeSet::new(), vec![]);
        for tick in 0..60 * 600 {
            wait(&mut w, 1);
            w.players[0].as_mut().unwrap().invulnerable = 100;
            carry(&mut w);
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
                // 오르간과 듣는 방을 지나는 것은 제 시험이 본다. 여기서는 다 지난 것으로 친다.
                for (room, group, door) in [(1, organ::SUNG, organ::TOP + Vec3::X * -2.0), (2, listen::PASSED, listen::doors()[1])] {
                    if w.place() == Place::Throne && w.room() == Some(room) && !w.level.group_on(group, w.tick) {
                        w.level.switches.iter_mut().filter(|s| s.group == group).for_each(|s| s.on_until = u32::MAX);
                        w.players.iter_mut().flatten().for_each(|p| p.seat(door + Vec3::Y * crate::RADIUS, Vec3::X));
                    }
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

    /// 첫 문에서 엔딩까지를 한 여정으로, 아무 데도 건너뛰지 않고 지난다. 혼자든 둘이든, 도중에 나갔다 와도 같다. 싸움은 제 시험이 있어 바로 끝낸다.
    #[test]
    fn the_stage_is_one_journey() {
        // 나갔다 오는 사람과 나가 있는 방이다. 나간 동안 남은 사람이 그 방을 혼자 넘는다.
        for (who, away) in [(&[0][..], None), (&[1], None), (&[0, 1], None), (&[0, 1], Some((0, 1))), (&[0, 1], Some((1, 2))), (&[0, 1], Some((1, 0)))] {
            let mut w = World::new(Level::of(Place::Throne));
            w.story = true;
            w.party.cleared = vec![Place::Garden, Place::Clock, Place::Crystal, Place::Heart];
            who.iter().for_each(|&i| w.join(i));
            let (mut rooms, mut still) = (vec![], 0);
            while w.place() == Place::Throne {
                if let Some(b) = &mut w.level.floor_mut().boss && b.awake && b.hp > 0.0 {
                    b.shield = 0;
                    let at = b.pos;
                    w.strike_boss(1e6, None, at);
                }
                if let Some((i, room)) = away {
                    match (w.room() == Some(room), w.players[i].is_some()) {
                        (true, true) if w.players.iter().flatten().count() == 2 => w.leave(i),
                        (false, false) if w.room().is_some() => w.join(i),
                        _ => {}
                    }
                }
                w.step([w.bot(0), w.bot(1)]);
                if let Some(room) = w.room().filter(|r| w.place() == Place::Throne && rooms.last() != Some(r)) {
                    rooms.push(room);
                }
                still = still.max(w.level.floor.as_ref().map_or(0, |f| f.throne.still));
                assert!(w.tick < 60 * 360, "{who:?} {away:?} {rooms:?} {:?}", w.players.each_ref().map(|p| p.as_ref().map(|p| p.pos)));
            }
            println!("{who:?} {away:?} {:.0}초", w.tick as f32 / 60.0);
            assert_eq!(rooms, [0, 1, 2, SPIRE], "{who:?} {away:?}");
            assert!(w.told.contains(&Scene::Ending) && still >= spire::HUSH, "{who:?} {away:?}");
        }
    }

    /// 한 사람이 옥좌의 동전과 이정표를 모두 얻는다.
    #[test]
    fn one_player_unlocks_everything() {
        use crate::solo::{Route, everything};
        fn who(w: &World, i: usize) -> Bot<'_> {
            Bot::new(w, i, w.players[i].as_ref().unwrap())
        }
        let route = |name, from, lit, play, ticks| Route { name, from, needs: &[], wand: None, lit, play, ticks };
        let routes = [
            route("두 식탁", Vec3::new(steps::FIRST - 2.1, 0.0, -3.0), &[steps::WALKED], |w, i, t| {
                // 두 식탁을 오가며 네 번 낮게 뛰어 건넌다. 자리마다 3초씩이다.
                const STOPS: [(f32, f32); 11] = [(4.0, -1.0), (11.0, -1.0), (11.0, 1.0), (19.0, 1.0), (19.0, -1.0), (27.0, -1.0), (27.0, 1.0), (25.0, 1.0), (45.0, 1.0), (45.0, -1.0), (52.0, -1.0)];
                let b = who(w, i);
                let (x, side) = STOPS[(t as usize / 180).min(STOPS.len() - 1)];
                Input { jump: b.p.ground.is_some() && b.p.pos.z.abs() < 2.4 && !b.p.held.jump, ..b.walk(Vec3::new(x, 0.0, side * steps::TABLE)) }
            }, 180 * 11),
            route("짝의 계단", organ::DOOR + Vec3::X * 2.0, &[steps::WALKED, organ::SUNG], |w, i, _| organ::tests::climb(w, i, 1 - i), 60 * 40),
            route("심장을 건너 제 계단", organ::stair(1, steps::CELL * 8.5).0, &[steps::WALKED, organ::SUNG], |w, i, _| organ::tests::climb(w, i, i), 60 * 40),
            route("윗길", listen::spot(-51.0, listen::UPPER, 0.0), &[steps::WALKED, organ::SUNG, listen::PASSED], |w, i, _| {
                let b = who(w, i);
                b.walk(listen::spot((listen::polar(b.p.pos).0 + 9.0).min(50.0), listen::UPPER, 0.0))
            }, 600),
        ];
        everything(Place::Throne, 0, &routes);
    }

    /// 마지막 문은 모두가 그 앞에 가만히 서야 열린다. 서성이거나 하나가 뒤에 남으면 열리지 않고, 둘째가 나가면 남은 사람만으로 열린다.
    #[test]
    fn the_last_door_opens_to_stillness() {
        let mut w = arena(Place::Throne, 9, &[0, 1]);
        for _ in 0..60 * 60 {
            if let Some(b) = &mut w.level.floor_mut().boss && b.awake && b.hp > 0.0 {
                b.shield = 0;
                let at = b.pos;
                w.strike_boss(1e6, None, at);
            }
            if w.level.floor.as_ref().unwrap().signed { break }
            w.step([w.bot(0), w.bot(1)]);
        }
        assert!(w.level.floor.as_ref().unwrap().signed);
        let gate = w.level.floor_mut().stage.gate.unwrap() + Vec3::Y * crate::RADIUS;
        let back = gate - Vec3::X * 12.0;
        let seat = |w: &mut World, i: usize, at: Vec3| w.players[i].as_mut().unwrap().seat(at, Vec3::X);
        seat(&mut w, 0, gate);
        seat(&mut w, 1, back);
        wait(&mut w, 400);
        assert!(w.finished.is_none(), "하나가 뒤에 남았는데 열렸다");
        seat(&mut w, 1, gate - Vec3::X * 0.5 + Vec3::Z);
        for t in 0..400 {
            let stick = glam::Vec2::new(0.0, if t / 12 % 2 == 0 { 0.6 } else { -0.6 });
            w.step([Input::default(), Input { stick, ..Input::default() }]);
        }
        assert!(w.finished.is_none(), "서성이는데 열렸다");
        w.leave(1);
        let left = (0..400).find(|_| { w.step([Input::default(); 2]); w.finished.is_some() });
        assert!(left.is_some_and(|t| t + 2 >= spire::HUSH), "{left:?}");
    }
}
