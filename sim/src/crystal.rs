//! 성 3층 "수정 온실".
//!
//! 방의 배치와 자동 입력은 `floor`에, 여기에는 이야기와 보스 반짝이 있다.

pub mod floor;

use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use crate::boss::{Arena, Boss, HazardKind, Prop, PropKind, TURN_TICKS, Touch};
use crate::castle::Place;
use crate::rpg::Element;
use crate::story::Speaker::{Boss as Queen, Keeper, One, Princess, Shadow, Two};
use crate::story::{Line, cry, say, shout, smile};
use crate::{DT, RADIUS, World};
pub(crate) use floor::{bot, goal, level};

pub(crate) const ENTER: &[Line] = &[
    say(One, "꽃까지 전부 수정이야. 건드리면 소리가 날 것 같아."),
    shout(Keeper, "만지지 말게! 온실 밖의 모리일세. 물이 붙들려서 다 굳어 버린 거라네."),
    say(Two, "저 새싹은 안 굳었는데요?"),
    say(Keeper, "새싹은 방울을 맞히면 쑥 자라네. 타고 올라가되, 금방 움츠러드니 머뭇거리지 말고."),
    say(One, "길을 막은 수정은요?"),
    say(Keeper, "힘껏 돌진하면 깨지네. 유리값은 안 받을 테니 걱정 말고."),
];
pub(crate) const BOSS: &[Line] = &[
    say(Queen(Place::Crystal), "노크도 없이 들어오네. 뭐, 나를 보러 온 거라면 이해할게."),
    say(Two, "거울만 보면서 말하고 있어..."),
    say(One, "물을 돌려받으러 왔어. 꽃들이 말라서 다 굳어 버렸잖아."),
    say(Queen(Place::Crystal), "굳은 게 아니라 완성된 거야. 이제 시들지 않잖아."),
    say(One, "자라지도 않지."),
    shout(Queen(Place::Crystal), "건방지네. 이 쇠 왕관에 손자국이라도 내면 수정 비를 맞을 줄 알아."),
    smile(One, "쇠라면 불에는 약하겠네."),
];
pub(crate) const WON: &[Line] = &[
    cry(Queen(Place::Crystal), "내 왕관이... 어, 이상하다. 목이 안 아파."),
    say(One, "그 무거운 걸 매일 쓰고 있었어?"),
    cry(Queen(Place::Crystal), "벗으면 아무도 안 볼 줄 알았지."),
    say(One, "지금도 보고 있는데."),
    smile(Queen(Place::Crystal), "...물은 가져가. 물의 대롱을 씨앗에 불면 어디서든 발판이 자랄 거야."),
    smile(One, "물의 옷이다. 움직일 때마다 찰랑거려."),
    cry(Princess, "그 도둑 말인데요. 밤마다 혼자 울어요. 유리 너머로 다 들려요."),
    say(Two, "울어요? 원소를 다 훔쳐 간 쪽이요?"),
    say(One, "만나서 직접 물어볼게요."),
    shout(Shadow, "누가 운다고 그래! 꼭대기에는 오지 마."),
];

/// 반짝의 동작. 그림도 이 번호를 본다.
pub mod act {
    pub const VANISH: u32 = 0;
    pub const PETALS: u32 = 1;
    pub const RAIN: u32 = 2;
    pub const DANCE: u32 = 3;
    /// 가짜 둘과 함께 나타난다.
    pub const TRICK: u32 = 4;
    /// 거울 둘을 세워 스스로를 지킨다.
    pub const MIRROR: u32 = 5;
    /// 꽃봉오리로 사람을 문다.
    pub const BUDS: u32 = 6;
}

/// 단계마다 도는 동작. 새로 배울 것이 맨 앞에 온다.
const PHASES: [&[u32]; 3] = [
    &[act::DANCE, act::RAIN, act::PETALS],
    &[act::TRICK, act::MIRROR, act::PETALS, act::DANCE, act::RAIN],
    &[act::BUDS, act::MIRROR, act::RAIN, act::DANCE, act::TRICK, act::PETALS],
];
const TRICK_TICKS: u32 = 340;
/// 건드린 가짜가 부풀다가 터질 때까지의 틱.
pub const SWELL: u32 = 45;
const PILLAR_LIFE: u32 = 480;
pub(crate) const PILLAR: f32 = 1.0;
pub(crate) const PILLAR_HP: f32 = 5.0;
/// 수정이 되어 남는 비의 크기. 다른 비보다 크다.
pub(crate) const SEED: f32 = 1.15;
const SHARDS: f32 = 45.0;
/// 소용돌이치는 꽃잎의 수, 크기, 초당 빠르기, 틱마다 휘는 각도. 크기로 곧게 나는 꽃잎과 가린다.
const WHIRL: (u32, f32, f32, f32) = (11, 0.5, 7.5, 0.007);
const MIRROR_LIFE: u32 = 1200;
const MIRROR_HP: f32 = 5.0;
/// 거울 하나가 멈춰 있는 틱. 둘이면 이 안에 다른 사람이 나머지를 멈춘다.
pub const MIRROR_STOP: u32 = 180;
const MIRROR_STOP_SOLO: u32 = 720;
const MIRROR_DAZE: u32 = 240;
/// 봉오리가 다물리기 시작하는 틱과 헛물고 시드는 틱.
pub const BITE: u32 = 60;
pub const WILT: u32 = 74;
const HOLD: u32 = 150;
const HOLD_SOLO: u32 = 72;

/// 사라졌다가 다시 나타나는 틱. 화난 뒤에는 서두른다.
pub fn blink(b: &Boss) -> u32 {
    if b.rage() { 42 } else { 60 }
}

/// 이번에 나타나서 할 동작.
fn next(b: &Boss) -> u32 {
    let turns = PHASES[(b.phase as usize).min(2)];
    turns[(b.round / 2) as usize % turns.len()]
}

/// 이번에 사라지면 나타날 자리. 미리 반짝여서 알린다. 여럿이면 하나만 진짜다. 화면을 가리지 않게 남쪽 끝은 비운다.
pub fn spots(b: &Boss) -> Vec<Vec3> {
    let spots = [(-4.5, -2.5), (4.5, 0.5), (0.0, -4.0), (-5.0, 1.0), (5.0, -2.5)];
    let all: &[(f32, f32)] = if next(b) == act::TRICK { &[(-5.5, -1.0), (0.0, -3.5), (5.5, -1.0)] } else { &spots[(b.round / 2) as usize % spots.len()..][..1] };
    all.iter().map(|&(x, z)| b.home + Vec3::new(x, 0.0, z)).collect()
}

/// `from`에서 `at` 쪽으로 꽃잎을 부채로 뿌린다.
pub(crate) fn fan(a: &mut Arena, from: Vec3, at: Vec3, count: u32, speed: f32) {
    let way = (at - from).with_y(0.0).normalize_or(Vec3::Z);
    for n in 0..count {
        let turn = (n as f32 - (count - 1) as f32 / 2.0) * 0.36;
        a.orb(from.with_y(0.9), Quat::from_rotation_y(turn) * way * speed, 0.45);
    }
}

/// 둘레로 퍼지며 휘어 도는 꽃잎. `gap`이면 `at`이 꽃잎 사이에 온다.
fn whirl(a: &mut Arena, from: Vec3, at: Vec3, gap: bool) {
    let (count, size, speed, bend) = WHIRL;
    let to = (at - from).with_y(0.0);
    // 닿을 때까지 휘는 만큼 미리 틀어 겨눈다.
    let lead = bend * to.length() / speed / DT / 2.0;
    for n in 0..count {
        let turn = (n as f32 + if gap { 0.5 } else { 0.0 }) * TAU / count as f32 - lead;
        a.orb(from.with_y(0.9), Quat::from_rotation_y(turn) * to.normalize_or(Vec3::Z) * speed, size);
    }
}

/// 사람마다 돌아가며 발밑에 봉오리를 심는다. 이미 봉오리 위에 있거나 물린 사람은 건너뛴다.
pub(crate) fn bud(a: &mut Arena, n: u32) {
    let near = |at: Vec3| a.props.iter().any(|p| p.kind == PropKind::Bud && (p.pos - at).with_y(0.0).length() < p.size + RADIUS + 0.3);
    let free: Vec<Vec3> = a.prey.iter().copied().filter(|&at| !near(at)).collect();
    if !free.is_empty() {
        a.prop(PropKind::Bud, free[n as usize % free.len()].with_y(0.5), 0.9, 1.0, WILT);
    }
}

/// 큰 비는 떨어진 자리에 기둥으로 남는다.
pub(crate) fn land(a: &mut Arena) {
    a.land(PropKind::Pillar, 3, PILLAR_LIFE);
}

/// 비틀거리고 나면 하던 공격을 그만두고 사라진다. 비틀거리는 동안은 모습을 바꾸지 않는다.
pub(crate) fn slump(b: &mut Boss) {
    if b.dazed == 1 && b.act != act::VANISH {
        b.act(act::VANISH);
    }
}

pub(crate) fn mirror(a: &mut Arena, x: f32) {
    a.prop(PropKind::Mirror, Vec3::new(x, 1.3, 0.0), 1.2, MIRROR_HP, MIRROR_LIFE);
}

/// 자리를 옮길 때마다 단계의 동작을 차례로 쓴다. 앞에서 만든 것이 남아 다음 동작과 겹친다.
pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let prey = a.nearest(b.pos);
    let rage = b.rage();
    if b.act == act::VANISH && b.ticks == 1 && b.shield >= TURN_TICKS {
        // 단계가 바뀌면 그 단계의 첫 동작부터 보인다.
        b.round = 0;
    }
    b.guard = a.count(PropKind::Mirror) > 0;
    land(a);
    for petal in a.hazards.iter_mut().filter(|h| h.kind == HazardKind::Orb && h.size == WHIRL.1) {
        petal.vel = Quat::from_rotation_y(WHIRL.3) * petal.vel;
    }
    let burst: Vec<Vec3> = a.props.iter().filter(|p| p.kind == PropKind::Double && p.hp <= 0.0 && p.ticks + 1 == p.life).map(|p| p.pos).collect();
    for at in burst {
        let to = a.nearest(at);
        fan(a, at, to, 4, 7.0);
    }
    match b.act {
        act::PETALS => {
            b.face(prey);
            let beat = if rage { 24 } else { 32 };
            let waves = if rage { 3 } else { 2 };
            if b.ticks > beat && b.ticks.is_multiple_of(beat) && b.ticks / beat <= waves + 1 {
                // 다음 물결은 앞 물결의 틈으로 날아간다.
                whirl(a, b.pos, prey, (b.ticks / beat) % 2 == 1);
            }
            if b.ticks > beat * (waves + 2) {
                b.act(act::VANISH);
            }
        }
        act::RAIN => {
            b.face(prey);
            b.pos.y = (b.pos.y + 0.03).min(b.home.y + 1.0);
            let every = if rage { 15 } else { 20 };
            if b.ticks > 30 && b.ticks <= 30 + every * 6 && (b.ticks - 30).is_multiple_of(every) {
                a.rock(prey, 0.9, 52);
                // 달아날 길 하나는 늘 남도록 쫓는 비 말고는 한 줄로만 내린다.
                let n = (b.ticks - 30) / every;
                let size = if n % 3 == 2 { SEED } else { 0.9 };
                a.rock(Vec3::new(a.west + 2.5 + n as f32 * 3.4, 0.0, if b.round % 4 < 2 { 3.5 } else { -3.5 }), size, 52);
            }
            if b.ticks > 60 + every * 6 {
                b.act(act::VANISH);
            }
        }
        act::DANCE => {
            // 빙글빙글 돌며 무대 가운데를 한 바퀴 돌고, 발을 구를 때마다 고리를 퍼뜨린다.
            let spin = b.ticks as f32 * 0.2;
            b.facing = Vec3::new(spin.cos(), 0.0, spin.sin());
            let turn = b.ticks as f32 * 0.03;
            b.pos = b.pos.move_towards(b.home + Vec3::new(turn.cos() * 4.0, 0.0, turn.sin() * 2.5 - 1.0), 0.09);
            let beat = if rage { 40 } else { 55 };
            if b.ticks.is_multiple_of(beat) && b.ticks / beat <= 3 {
                a.ring(b.pos.with_y(0.0), 8.0);
            }
            if b.phase == 2 && b.ticks % beat == beat / 2 && b.ticks / beat < 3 {
                bud(a, b.ticks / beat);
            }
            if b.ticks > beat * 3 + 40 {
                b.act(act::VANISH);
            }
        }
        act::TRICK => {
            // 꽃잎은 진짜만 뿌린다.
            b.face(prey);
            if b.ticks % 90 == 70 {
                fan(a, b.pos, prey, 3, 8.0);
            }
            if b.ticks > TRICK_TICKS || b.ticks > 60 && a.count(PropKind::Double) == 0 {
                a.props.iter_mut().filter(|p| p.kind == PropKind::Double).for_each(|p| p.life = 0);
                b.act(act::VANISH);
            }
        }
        act::MIRROR => {
            b.face(prey);
            if b.ticks == 1 && !b.guard {
                [a.west + 3.0, a.east - 3.0].into_iter().for_each(|x| mirror(a, x));
            }
            if b.ticks > 70 {
                b.act(act::VANISH);
            }
        }
        act::BUDS => {
            b.face(prey);
            if b.ticks % 80 == 20 && b.ticks < 260 {
                bud(a, b.ticks / 80);
            }
            if b.ticks > 290 {
                b.act(act::VANISH);
            }
        }
        _ => {
            b.face(prey);
            let gone = blink(b);
            if b.ticks == 1 {
                // 비틀거려 속임수가 끊겨도 가짜가 남아 다음 자리와 겹치지 않게 한다.
                a.props.iter_mut().filter(|p| p.kind == PropKind::Double).for_each(|p| p.life = 0);
            }
            if b.ticks == gone {
                let mut spots = spots(b);
                // 차례가 정해져 있으면 두 번째 싸움부터는 보지 않고도 안다.
                b.pos = spots.swap_remove((b.hp * 7.0) as usize % spots.len());
                // 사이를 가로지르지 않고 새 자리에서 피어난다.
                b.prev_pos = b.pos;
                for at in spots {
                    a.prop(PropKind::Double, at, 1.2, 1.0, TRICK_TICKS * 2);
                }
            }
            if b.ticks > gone + 25 {
                b.act(next(b));
            }
        }
    }
    let float = b.home.y + (b.ticks as f32 * 0.07).sin() * 0.15;
    if b.act != act::RAIN {
        b.pos.y += (float - b.pos.y) * 0.1;
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    let solo = a.solo;
    let p = &mut a.props[n];
    let body = matches!(how, Touch::Dash | Touch::Hook | Touch::Pound);
    match (p.kind, how) {
        (PropKind::Pillar, Touch::Dash | Touch::Pound) => p.flung = Some(SHARDS),
        (PropKind::Pillar, Touch::Bubble(_, element)) => {
            p.hp -= if element == Some(Element::Fire) { PILLAR_HP } else { 1.0 };
            if p.hp <= 0.0 {
                p.life = 0;
            }
        }
        (PropKind::Double, _) if p.hp > 0.0 => (p.hp, p.life) = (0.0, p.ticks + SWELL),
        (PropKind::Mirror, _) if body || matches!(how, Touch::Bubble(..)) && p.down == 0 => {
            p.hp -= if body { MIRROR_HP } else { 1.0 };
            if p.hp <= 0.0 {
                (p.hp, p.down) = (MIRROR_HP, if solo { MIRROR_STOP_SOLO } else { MIRROR_STOP });
            }
            a.unlock(b, MIRROR_DAZE);
        }
        (PropKind::Bud, _) => match p.holds {
            // 물린 사람이 미리 불어 둔 방울로는 열리지 않는다.
            Some(held) => {
                if held != who && (body || matches!(how, Touch::Bubble(..))) {
                    p.life = 0;
                }
            }
            None if !body && p.ticks >= BITE => {
                // 혼자면 구해 줄 사람이 없어 곧 저절로 열린다.
                (p.holds, p.life) = (Some(who), p.ticks + if solo { HOLD_SOLO } else { HOLD });
                p.hp = if solo { 0.0 } else { 1.0 };
            }
            _ => {}
        },
        _ => {}
    }
    false
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    let (p, floor) = (w.players[i].as_ref()?, w.level.floor.as_ref()?);
    let of = |kind| floor.props.iter().filter(move |q| q.kind == kind);
    if let Some(bud) = of(PropKind::Bud).find(|q| q.holds.is_some_and(|held| held != i)) {
        return Some((bud.pos, true));
    }
    let away = |q: &Prop| (p.pos - q.pos).with_y(0.0);
    if let Some(bud) = of(PropKind::Bud).find(|q| q.holds.is_none() && away(q).length() < 2.4) {
        return Some((p.pos + away(bud).normalize_or((boss.home - p.pos).with_y(0.0).normalize_or(Vec3::Z)) * 3.0, false));
    }
    // 둘이면 하나씩 맡고, 혼자면 가까운 것부터 멈춘다.
    let far = |q: &Prop| if w.solo() { away(q).length() } else if (q.pos.x > boss.home.x) == (i == 1) { 0.0 } else { 100.0 };
    let mirror = of(PropKind::Mirror).min_by(|a, b| (a.down > 0, far(a)).partial_cmp(&(b.down > 0, far(b))).unwrap())?;
    (mirror.down == 0).then_some((mirror.pos, true))
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    let any = |kind, is: fn(&Prop) -> bool| props.iter().any(|p| p.kind == kind && is(p));
    let held = |p: &&Prop| p.kind == PropKind::Bud && p.holds.is_some();
    if props.iter().filter(held).count() == 1 && props.iter().any(|p| held(&p) && p.hp > 0.0) {
        Some("봉오리를 쏴 동료를 구하라")
    } else if any(PropKind::Bud, |p| p.holds.is_some()) {
        Some("물렸다! 곧 저절로 열린다")
    } else if any(PropKind::Bud, |p| p.holds.is_none()) {
        Some("봉오리가 다물기 전에 비켜라")
    } else if any(PropKind::Mirror, |p| p.down > 0) {
        Some("남은 거울도 어서 멈춰라")
    } else if any(PropKind::Mirror, |_| true) {
        Some("양쪽 끝의 빛나는 거울을 멈춰라")
    } else if b.act == act::TRICK {
        Some("왕관을 쓴 여왕이 진짜다")
    } else {
        any(PropKind::Pillar, |p| p.flung.is_none()).then_some("수정 기둥을 대시로 깨라")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use crate::castle::walk;
    use crate::rpg::FLAME;
    use glam::Vec2;

    const STILL: [Input; 2] = [Input { stick: Vec2::ZERO, jump: false, roll: false, attack: false, special: false, dash: false, swap: false, menu: false }; 2];
    const SOLO_AND_DUO: [&[usize]; 3] = [&[0], &[1], &[0, 1]];

    /// 반짝이 깨어 `act`를 막 시작한 무대. 사람은 문 쪽에 선다.
    fn stage(phase: usize, who: &[usize], act: u32) -> World {
        let mut w = crate::boss::tests::arena(Place::Crystal, phase, who);
        w.step(STILL);
        (0..2).for_each(|i| put(&mut w, i, Vec3::new(156.0, 0.5, 5.0 - i as f32), Vec3::X));
        w.step(STILL);
        let b = queen(&mut w);
        b.phase = phase as u32;
        b.hp = b.max * [1.0, 0.6, 0.3][phase];
        b.shield = 0;
        b.act(act);
        w
    }

    fn queen(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    fn put(w: &mut World, i: usize, pos: Vec3, facing: Vec3) {
        if let Some(p) = &mut w.players[i] {
            (p.pos, p.prev_pos, p.facing, p.vel) = (pos, pos, facing, Vec3::ZERO);
        }
    }

    fn count(w: &World, kind: PropKind) -> usize {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == kind).count()
    }

    fn give(w: &mut World, kind: PropKind, pos: Vec3, size: f32, hp: f32, life: u32) {
        let floor = w.level.floor_mut();
        let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 150.0, east: 176.0 };
        a.prop(kind, pos, size, hp, life);
    }

    /// `i`만 누른다.
    fn press(i: usize, input: Input) -> [Input; 2] {
        let mut inputs = STILL;
        inputs[i] = input;
        inputs
    }

    #[test]
    fn rain_leaves_pillars() {
        for who in SOLO_AND_DUO {
            let mut w = stage(0, who, act::RAIN);
            let mut most = 0;
            for _ in 0..300 {
                w.step(STILL);
                most = most.max(count(&w, PropKind::Pillar));
            }
            assert_eq!(most, 2);
            (0..PILLAR_LIFE).for_each(|_| w.step(STILL));
        }
    }

    /// 누구의 대시든 기둥을 깨서 여왕에게 날린다. 불은 한 번에, 다른 방울은 다섯 번에 없앤다.
    #[test]
    fn pillars_shatter_into_the_queen() {
        let at = Vec3::new(156.0, 1.0, 0.0);
        for i in 0..2 {
            let mut w = stage(0, &[i], act::DANCE);
            let hp = queen(&mut w).hp;
            give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 600);
            put(&mut w, i, at + Vec3::new(-3.0, -0.5, 0.0), Vec3::X);
            w.step(press(i, Input { dash: true, ..Default::default() }));
            (0..70).for_each(|_| w.step(STILL));
            assert!(queen(&mut w).hp <= hp - SHARDS && count(&w, PropKind::Pillar) == 0, "{i}");
        }
        for (element, hits) in [(Some(Element::Fire), 1), (None, 5)] {
            let mut w = stage(0, &[0], act::DANCE);
            give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 600);
            for n in 0..hits {
                assert_eq!(count(&w, PropKind::Pillar), 1, "{element:?} {n}");
                assert!(w.shoot_prop(at, 0.3, 10.0, element, 0));
                w.step(STILL);
            }
            assert_eq!((count(&w, PropKind::Pillar), queen(&mut w).dazed), (0, 0));
        }
    }

    #[test]
    fn pillars_and_mirrors_cannot_be_walked_through() {
        let mut w = stage(0, &[0], act::DANCE);
        let at = Vec3::new(156.0, 1.0, 0.0);
        give(&mut w, PropKind::Pillar, at, 1.0, PILLAR_HP, 600);
        put(&mut w, 0, at + Vec3::new(-3.0, -0.5, 0.0), Vec3::X);
        for _ in 0..60 {
            w.step(press(0, Input { stick: walk(&w, 0, at), ..Default::default() }));
            assert!((w.players[0].as_ref().unwrap().pos - at).with_y(0.0).length() > 1.0);
        }
    }

    /// 가짜를 겨눠 쏘면 가짜에 맞고, 부풀 틈을 준 뒤 꽃잎을 뿌린다.
    #[test]
    fn a_shot_fake_swells_and_then_bursts() {
        for who in SOLO_AND_DUO {
            for weapon in [0, FLAME] {
                let i = who[0];
                let mut w = stage(1, who, act::VANISH);
                w.party.own(weapon);
                w.heroes[i].weapon = weapon;
                queen(&mut w).round = 0;
                while queen(&mut w).act != act::TRICK {
                    w.step(STILL);
                }
                assert_eq!(count(&w, PropKind::Double), 2);
                let fake = w.level.floor_mut().props[0].pos;
                assert!(fake.distance(queen(&mut w).pos) > 4.0);
                let hp = queen(&mut w).hp;
                put(&mut w, i, (fake + Vec3::Z * 4.0).with_y(0.5), Vec3::NEG_Z);
                w.step(press(i, Input { attack: true, ..Default::default() }));
                let swells = |w: &World| w.level.floor.as_ref().unwrap().props.iter().any(|p| p.hp <= 0.0);
                (0..30).take_while(|_| !swells(&w)).count();
                (0..30).for_each(|_| if !swells(&w) { w.step(STILL) });
                assert!(swells(&w) && queen(&mut w).hp == hp, "{who:?} {weapon}");
                let orbs = |w: &World| w.level.floor.as_ref().unwrap().hazards.iter().filter(|h| h.pos.distance(fake.with_y(0.9)) < 0.5).count();
                let warned = (0..90).take_while(|_| { w.step(STILL); orbs(&w) == 0 }).count();
                assert!((30..90).contains(&warned), "{warned}");
                assert_eq!((orbs(&w), count(&w, PropKind::Double)), (4, 1));
            }
        }
    }

    /// 두 거울이 함께 멈춰야 보호가 풀린다. 혼자면 기다려 주는 시간이 길다.
    #[test]
    fn both_mirrors_break_the_guard() {
        for (who, late, broken) in [(&[0][..], 700, true), (&[1], 700, true), (&[0], 730, false), (&[0, 1], 170, true), (&[0, 1], 190, false)] {
            let mut w = stage(1, who, act::MIRROR);
            (0..3).for_each(|_| w.step(STILL));
            assert!(queen(&mut w).guard && count(&w, PropKind::Mirror) == 2);
            let first = who[0];
            w.touch(0, Touch::Dash, first);
            for _ in 0..late {
                // 이 시험은 시간만 본다.
                w.heroes.iter_mut().for_each(|h| h.hp = 100.0);
                w.step(STILL);
            }
            let n = w.level.floor_mut().props.iter().position(|p| p.kind == PropKind::Mirror && p.pos.x > 163.0).unwrap();
            w.touch(n, Touch::Hook, who[who.len() - 1]);
            assert_eq!((queen(&mut w).guard, queen(&mut w).dazed > 200), (!broken, broken), "{who:?} {late}");
        }
    }

    /// 대시, 갈고리, 다섯 방울로 멈추고, 아무도 풀지 않아도 거울은 언젠가 사라진다.
    #[test]
    fn mirrors_stop_by_dash_hook_or_bubbles_and_fade_by_themselves() {
        for i in 0..2 {
            for (from, input) in [(3.0, Input { dash: true, ..Default::default() }), (8.0, Input { special: true, ..Default::default() }), (8.0, Input { attack: true, ..Default::default() })] {
                let mut w = stage(1, &[i], act::MIRROR);
                (0..3).for_each(|_| w.step(STILL));
                put(&mut w, i, Vec3::new(153.0 + from, 0.5, 0.0), Vec3::NEG_X);
                let stopped = |w: &World| w.level.floor.as_ref().unwrap().props.iter().any(|p| p.down > 0);
                let took = (0..110).take_while(|_| { w.step(press(i, input)); !stopped(&w) }).count();
                assert!(took < 110, "{i} {input:?}");
            }
        }
        let mut w = stage(1, &[0], act::MIRROR);
        for _ in 0..MIRROR_LIFE + 5 {
            w.heroes[0].hp = 100.0;
            w.step(STILL);
        }
        assert!(!queen(&mut w).guard);
    }

    /// 물 때까지 1초가 있어 걸어서 피하고, 물리면 동료가 바로 구하거나 저절로 열린다. 물린 동안에는 다치지 않는다.
    #[test]
    fn buds_can_be_dodged_and_always_let_go() {
        let here = Vec3::new(156.0, 0.5, 4.0);
        let held = |w: &World| w.level.floor.as_ref().unwrap().props.iter().any(|p| p.holds.is_some());
        for (who, longest) in [(&[0][..], HOLD_SOLO), (&[1], HOLD_SOLO), (&[0, 1], HOLD)] {
            let i = who[0];
            for flee in [true, false] {
                let mut w = stage(2, who, act::MIRROR);
                (0..75).for_each(|_| w.step(STILL));
                put(&mut w, 1, Vec3::new(170.0, 0.5, 5.0), Vec3::X);
                put(&mut w, i, here, Vec3::X);
                w.step(STILL);
                give(&mut w, PropKind::Bud, here, 0.9, 1.0, WILT);
                let mut time = 0;
                for t in 0..300 {
                    w.level.floor_mut().hazards.clear();
                    let shut = held(&w);
                    if shut {
                        // 물린 사람 위로 고리가 지나가게 한다.
                        let hp = w.heroes[i].hp;
                        let floor = w.level.floor_mut();
                        let mut a = Arena { prey: vec![], hazards: &mut floor.hazards, props: &mut floor.props, solo: true, push: Vec3::ZERO, west: 150.0, east: 176.0 };
                        a.ring(here.with_y(0.0), 8.0);
                        w.step(STILL);
                        assert_eq!(w.heroes[i].hp, hp);
                        time += 1;
                    } else {
                        // 알아차리는 데 0.3초를 준다.
                        let go = if flee && t > 18 { walk(&w, i, here - Vec3::Z * 5.0) } else { Vec2::ZERO };
                        w.step(press(i, Input { stick: go, ..Default::default() }));
                    }
                }
                assert_eq!(time > 0, !flee, "{who:?}");
                assert!(time <= longest + 1, "{who:?} {time}");
            }
        }
        // 동료의 방울은 놓아주고, 물린 사람의 방울은 듣지 않는다.
        for (friend, free) in [(1, true), (0, false)] {
            for how in [Touch::Dash, Touch::Bubble(10.0, None)] {
                let mut w = stage(2, &[0, 1], act::MIRROR);
                give(&mut w, PropKind::Bud, here, 0.9, 1.0, 300);
                let bud = &mut w.level.floor_mut().props[0];
                bud.ticks = BITE;
                w.touch(0, Touch::Bump, 0);
                assert!(held(&w));
                w.touch(0, how, friend);
                w.step(STILL);
                assert_eq!(held(&w), !free);
            }
        }
    }

    #[test]
    fn hints_fit_the_screen_and_every_phase_starts_with_its_own_trick() {
        for (phase, first) in [act::DANCE, act::TRICK, act::BUDS].into_iter().enumerate() {
            let mut w = crate::boss::tests::arena(Place::Crystal, phase, &[0]);
            if phase > 0 {
                w.step(STILL);
                put(&mut w, 0, Vec3::new(156.0, 0.5, 5.0), Vec3::X);
                w.step(STILL);
                let b = queen(&mut w);
                b.act(act::RAIN);
                b.hp -= 2.0;
            }
            let mut seen = act::VANISH;
            for _ in 0..300 {
                put(&mut w, 0, Vec3::new(156.0, 0.5, 5.0), Vec3::X);
                w.step(STILL);
                let floor = w.level.floor_mut();
                let b = floor.boss.as_ref().unwrap();
                assert!(hint(b, &floor.props).is_none_or(|h| h.chars().count() <= 22));
                if seen == act::VANISH && b.phase == phase as u32 {
                    seen = b.act;
                }
            }
            assert_eq!(seen, first, "{phase}");
        }
    }

    /// 거울이나 제 기둥에 비틀거린 여왕은 하던 동작을 되풀이하지 않는다. 되풀이하면 끝없이 비틀거리게 할 수 있다.
    #[test]
    fn a_dazed_queen_never_repeats_the_same_act() {
        for act in [act::MIRROR, act::RAIN] {
            let mut w = stage(1, &[0, 1], act);
            while queen(&mut w).dazed == 0 {
                w.step(STILL);
                assert_eq!(queen(&mut w).act, act);
                (0..w.level.floor_mut().props.len()).for_each(|n| w.touch(n, Touch::Dash, n % 2));
            }
            while queen(&mut w).dazed > 0 {
                w.step(STILL);
            }
            w.step(STILL);
            assert_eq!((queen(&mut w).act, count(&w, PropKind::Mirror)), (act::VANISH, 0), "{act}");
        }
    }

    /// 나타나자마자 비틀거려 다시 사라져도 가짜가 늘거나 진짜와 겹치지 않는다.
    #[test]
    fn fakes_never_pile_up() {
        for shift in 0..12 {
            let mut w = stage(1, &[0], act::VANISH);
            queen(&mut w).round = 0;
            while count(&w, PropKind::Double) == 0 {
                w.step(STILL);
            }
            queen(&mut w).hp -= shift as f32;
            queen(&mut w).daze(70);
            for _ in 0..240 {
                w.step(STILL);
                let at = queen(&mut w).pos;
                let trick = queen(&mut w).act == act::TRICK;
                assert!(count(&w, PropKind::Double) <= 2);
                assert!(!trick || w.level.floor_mut().props.iter().all(|p| p.pos.distance(at) > 3.0), "{shift}");
            }
        }
    }

    /// 물린 사람 밑에는 새 봉오리가 돋지 않아, 풀려나 달아나면 다시 물리지 않는다.
    #[test]
    fn one_bite_never_becomes_a_chain() {
        for who in SOLO_AND_DUO {
            for dir in 0..8 {
                let mut w = stage(2, who, act::BUDS);
                put(&mut w, 1, Vec3::new(160.0, 0.5, 4.0), Vec3::X);
                put(&mut w, who[0], Vec3::new(157.0, 0.5, 0.0), Vec3::X);
                let (mut bites, mut was) = (0, false);
                // 다음 봉오리가 새로 물 수 있는 때(239틱) 앞까지만 본다.
                for _ in 0..230 {
                    let held = w.level.floor_mut().props.iter().any(|p| p.holds == Some(who[0]));
                    bites += u32::from(held && !was);
                    was = held;
                    let turn = dir as f32 * TAU / 8.0;
                    let stick = if bites > 0 { Vec2::new(turn.cos(), turn.sin()) } else { Vec2::ZERO };
                    w.level.floor_mut().hazards.clear();
                    w.step(press(who[0], Input { stick, ..Default::default() }));
                    let floor = w.level.floor.as_ref().unwrap();
                    let me = w.players[who[0]].as_ref().unwrap().pos;
                    assert!(!held || !floor.props.iter().any(|p| p.kind == PropKind::Bud && p.holds.is_none() && p.pos.distance(me) < 1.4));
                }
                assert_eq!(bites, 1, "{who:?} {dir}");
            }
        }
    }

    /// 봉오리는 곁의 동료가 아니라 물린 사람을 감싸고, 나갔다 들어온 사람은 놓아준다.
    #[test]
    fn a_bud_wraps_the_one_it_holds() {
        let at = Vec3::new(165.0, 0.5, 4.0);
        let mut w = stage(2, &[0, 1], act::MIRROR);
        put(&mut w, 1, at + Vec3::X * 1.2, Vec3::X);
        put(&mut w, 0, at, Vec3::X);
        give(&mut w, PropKind::Bud, at, 0.9, 1.0, 300);
        w.level.floor_mut().props[0].ticks = BITE;
        w.touch(0, Touch::Bump, 1);
        w.step(STILL);
        let bud = w.level.floor_mut().props[0].clone();
        assert!(bud.holds == Some(1) && bud.pos.distance(w.players[1].as_ref().unwrap().pos) < 0.1, "{bud:?}");
        w.leave(1);
        // 넓은 층에서는 동료 곁으로 들어오므로 동료를 먼 자리에 둔다.
        w.players[0].as_mut().unwrap().safe = at - Vec3::X * 6.0;
        w.join(1);
        (0..2).for_each(|_| w.step(STILL));
        assert_eq!(count(&w, PropKind::Bud), 0);
    }

    /// 꽃잎은 휘어 돌면서도 가만히 선 사람에게 닿는다.
    #[test]
    fn whirling_petals_bend_towards_whoever_stands_still() {
        for far in [4.0, 6.0, 8.0] {
            let (mut hazards, mut props) = (vec![], vec![]);
            let from = Vec3::new(163.0, 1.7, 0.0);
            let at = Vec3::new(163.0 - far, 0.5, 0.0);
            let mut a = Arena { prey: vec![at], hazards: &mut hazards, props: &mut props, solo: true, push: Vec3::ZERO, west: 150.0, east: 176.0 };
            whirl(&mut a, from, at, false);
            let hit = (0..120).any(|_| {
                for h in &mut hazards {
                    h.vel = Quat::from_rotation_y(WHIRL.3) * h.vel;
                    h.pos += h.vel * DT;
                }
                hazards.iter().any(|h| h.touches(at))
            });
            assert!(hit, "{far}");
        }
    }
}
