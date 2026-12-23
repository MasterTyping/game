//! 꼭대기 "성의 심장".
//!
//! 배치는 `layout`, 자동 입력과 할 일 줄은 `bot`에 있다.

use glam::{Quat, Vec3};

use crate::boss::{Arena, Boss, Prop, PropKind, Touch};
use crate::castle::Place;
use crate::rpg::Element;
use crate::story::Speaker::{self, Keeper, One, Princess, Shadow, Two};
use crate::story::{Line, cry, say, shout, smile};
use crate::{World, clock, crystal, garden};

mod bot;
pub mod layout;

pub(crate) use bot::{bot, goal};
pub(crate) use layout::level;

const THIEF: Speaker = Speaker::Boss(Place::Heart);

pub(crate) const ENTER: &[Line] = &[
    say(One, "유리구슬마다 원소 조각이 갇혀 있어. 되찾은 게 전부가 아니었구나."),
    shout(Princess, "저 여기 있어요! 성이 많이 내려앉았어요. 발밑을 조심해서 올라와요!"),
    shout(Keeper, "아래층의 모리일세! 먹구름은 바람, 쇠문은 불, 씨앗은 물의 대롱이네. 바꿔 가며 불게!"),
    cry(Shadow, "...정말 왔네. 돌아가. 혼자 있고 싶어."),
    say(Two, "밤마다 운다면서. 정말 혼자 있고 싶은 거 맞아?"),
    say(One, "어디까지 왔는지 다 알고 있었잖아."),
    say(Shadow, "...시끄러워서 들린 거야."),
];

pub(crate) const BOSS: &[Line] = &[
    shout(THIEF, "거기 서! 공주님을 데려가려는 거잖아."),
    say(One, "맞아. 데리러 왔어."),
    cry(THIEF, "그럼 나는?"),
    say(Two, "...그래서 가둔 거야?"),
    say(One, "가둬 두면 노래도 못 들어. 성까지 떨어지고 있다고."),
    shout(THIEF, "알아! 아는데, 보내 주면 다시는 안 올 거잖아!"),
    shout(One, "온다. 도둑이 모습을 바꾸면 대롱도 바꾸자."),
];

pub(crate) const WON: &[Line] = &[
    cry(THIEF, "보지 마. 두건... 두건 돌려줘."),
    say(One, "구름이었구나. 이렇게 조그만."),
    cry(THIEF, "밤마다 창밖에서 노래를 들었어. 노래가 끝나면 불이 꺼지고, 또 나 혼자였어."),
    cry(THIEF, "원소도 공주님도 곁에 두면 괜찮을 줄 알았는데. 그날부터 노래를 안 하더라."),
    say(Two, "그런데도 돌려준다는 말은 못 했고."),
    cry(Princess, "창문을 두드리지 그랬어."),
    cry(THIEF, "...열어 줄 줄 몰랐어."),
    smile(One, "그럼 이번에는 네가 열어 드려. 저 빛나는 문까지 같이 가자."),
];

pub(crate) const ENDING: &[Line] = &[
    cry(THIEF, "열었어. ...미안해, 공주님. 전부 다."),
    say(Princess, "무서웠어. 화도 났고."),
    cry(THIEF, "응..."),
    smile(Princess, "그래도 사과는 받을게. 창밖에 누가 있는 건 알았는데, 나도 말을 안 걸었거든."),
    smile(One, "온실에서 물소리가 나요. ...잠깐, 바닥이 올라가고 있어요."),
    smile(Two, "진짜네. 구름이 벌써 발밑이야!"),
    smile(Keeper, "내 모자! ...됐네, 가라지. 이렇게 높은 데서 잃어버리는 건 나쁘지 않군."),
    cry(THIEF, "그럼... 나는 이제 갈게."),
    say(Princess, "어디로?"),
    cry(THIEF, "...창밖?"),
    smile(Princess, "오늘은 안에서 들어. 내 옆자리를 비워 뒀어."),
    smile(One, "노래 끝나면 성 구경시켜 줘. 여기는 네가 제일 잘 알잖아."),
    smile(Two, "길 잃어버리면 네 탓이다."),
    smile(Keeper, "놀다가 배고프면 가게로 오게. 수박을 잘라 두지. 오늘은 외상도 받겠네."),
    smile(THIEF, "...응. 갈게. 꼭 갈게."),
    smile(Princess, "그럼 시작할게요. 첫 곡은 오늘 처음 자리에 앉은 손님을 위해서."),
];

/// 원소 도둑의 동작. 십의 자리가 단계이고 그림도 이 번호를 본다.
pub mod act {
    /// 단계가 시작될 때 모습을 바꾼다. 이때는 다치지 않는다.
    pub const CHANGE: u32 = 0;
    pub const DRIFT: u32 = 1;
    /// 3단계: 떠다니다가 눈물 셋을 흘리는 틱.
    pub const SNIFF: u32 = 34;
    /// 훔친 물건을 던진다. 떨어진 것은 되돌려줄 수 있다.
    pub const THROW: u32 = 6;
    /// 훔친 장치로 스스로를 지킨다.
    pub const GUARD: u32 = 7;
    /// 1단계: 망토를 휘둘러 바람 칼을 차례로 날린다.
    pub const SWEEP: u32 = 2;
    /// 1단계: 웅크렸다가 곧장 덮치기를 두 번 한다.
    pub const DIVE: u32 = 3;
    /// 한 번 덮치는 데 걸리는 틱과 그중 웅크리는 틱.
    pub const LUNGE: u32 = 80;
    pub const CROUCH: u32 = 38;
    /// 2단계: 무대 가운데서 맴돌며 나선으로 뿌린다.
    pub const SPIRAL: u32 = 12;
    /// 2단계: 내리찍어 고리를 잇달아 퍼뜨린다.
    pub const STOMP: u32 = 13;
    /// 2단계: 톱니를 굴린다. 사슬에 묶여서도 한다.
    pub const GEARS: u32 = 18;
    /// 3단계: 우박이 한쪽 끝에서 반대쪽까지 줄지어 떨어진다.
    pub const HAIL: u32 = 22;
    /// 3단계: 엉엉 울면서 사방으로 눈물을 튀긴다.
    pub const SOB: u32 = 23;
}

/// 단계마다 도는 동작. 네 번째는 3단계의 마무리다.
const TURNS: [&[u32]; 4] = [
    &[act::SWEEP, act::THROW, act::DIVE, act::GUARD],
    &[act::GUARD, act::GEARS, act::THROW, act::STOMP, act::SPIRAL],
    &[act::HAIL, act::GUARD, act::SOB],
    &[act::GUARD, act::THROW, act::SOB, act::HAIL],
];
/// 던지는 것의 크기. 크기에 따라 건초, 태엽 폭탄, 수정 기둥이 되고 나머지는 부서진다.
const THROWS: [&[f32]; 4] = [
    &[0.9, garden::LAST_SEED, 0.9, 0.9, garden::LAST_SEED],
    &[clock::BOMB_SEED, 0.9, clock::BOMB_SEED, 0.9, clock::BOMB_SEED, 0.9],
    &[0.9, crystal::SEED, 0.9, 0.9, crystal::SEED, 0.9],
    &[garden::LAST_SEED, 0.9, clock::BOMB_SEED, 0.9, 0.9, crystal::SEED],
];
/// 지키는 동안 더 떠오르는 높이. 장치 사이로 지나다닐 수 있게 비킨다.
const HIGH: f32 = 2.4;

/// 지금 몇 단계인지. 0부터 2까지다. 마무리도 3단계의 모습이다.
fn stage(b: &Boss) -> u32 {
    b.phase.min(2)
}

/// 단계마다 약점이 바뀐다.
pub(crate) fn weakness(b: &Boss) -> Element {
    [Element::Wind, Element::Fire, Element::Water][stage(b) as usize]
}

/// 비틀거리면 하던 공격을 그만두고 손이 닿는 높이로 내려앉는다.
pub(crate) fn slump(b: &mut Boss) {
    // 앞의 보스들보다 금방 정신을 차린다.
    b.dazed = b.dazed.min(170);
    b.pos.y = b.pos.y.min((b.pos.y - 0.1).max(b.home.y));
    if b.act % 10 != act::DRIFT {
        b.act(stage(b) * 10 + act::DRIFT);
    }
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    // 다른 층에서 훔친 물건은 그 층의 규칙대로 움직인다.
    a.land(PropKind::Bale, 2, 720);
    crystal::land(a);
    clock::machines(a);
    clock::armor(b, a);
    if b.dazed > 0 {
        return;
    }
    let high = a.props.iter().any(|p| p.kind.guards());
    if high {
        // 거울이 먼저 저절로 사라졌으면 남은 바람개비만 멈춰 있어도 풀린다.
        a.unlock(b, 240);
        if b.dazed > 0 {
            return;
        }
    }
    b.guard |= high;
    let stage = stage(b);
    let prey = a.nearest(b.pos);
    let rage = b.rage();
    let drift = stage * 10 + act::DRIFT;
    let middle = Vec3::new((a.west + a.east) / 2.0 + 1.0, b.home.y + if high { HIGH } else { 0.0 }, -0.5);
    if b.act == act::CHANGE && b.ticks == 1 {
        (b.act, b.shield) = (stage * 10 + act::CHANGE, 100);
    }
    let t = b.ticks;
    let turned = |turn: f32| Quat::from_rotation_y(turn) * Vec3::X;
    if b.act != act::DIVE {
        b.face(prey);
    }
    match b.act {
        act::SWEEP => {
            // 한쪽 끝에서 다른 쪽 끝으로 훑으므로 거슬러 건너면 피한다.
            if (35..77).contains(&t) && t.is_multiple_of(7) {
                let side = if b.round.is_multiple_of(4) { 1.0 } else { -1.0 };
                let turn = Quat::from_rotation_y(side * ((t - 35) as f32 / 7.0 - 2.5) * 0.26);
                a.orb(b.pos.with_y(1.0), turn * b.facing * 11.5, 0.5);
            }
            if t > 100 {
                b.act(drift);
            }
        }
        act::DIVE => {
            let since = t % act::LUNGE;
            if since < act::CROUCH {
                b.face(prey);
                b.pos.y = b.pos.y.max(b.home.y + since as f32 * 0.03);
            } else if since < 72 {
                b.pos += b.facing * 0.36;
                b.pos.y = (b.pos.y - 0.2).max(1.5);
                b.pos.x = b.pos.x.clamp(a.west + 3.0, a.east - 3.0);
                b.pos.z = b.pos.z.clamp(-5.0, 2.5);
            }
            if t > act::LUNGE * 2 {
                b.act(drift);
            }
        }
        act::SPIRAL => {
            b.pos = b.pos.move_towards(middle, 0.16);
            let every = if rage { 10 } else { 12 };
            if (45..165).contains(&t) && t.is_multiple_of(every) {
                for arm in 0..4 {
                    let dir = turned(t as f32 * 0.021 + (arm as f32 / 4.0) * std::f32::consts::TAU);
                    a.orb(b.pos.with_y(0.9), dir * 8.0, 0.45);
                }
            }
            if t > 190 {
                b.act(drift);
            }
        }
        act::STOMP => {
            // 솟았다가 찍기를 되풀이한다.
            let hop = t % 45;
            b.pos.y = if hop < 28 { b.home.y + hop as f32 * 0.09 } else { (b.pos.y - 0.4).max(1.6) };
            if hop == 36 {
                a.ring(b.pos.with_y(0.0), if rage { 9.5 } else { 8.0 });
            }
            // 사슬에 묶이면 뛰지 못한다.
            if t >= 135 || b.chain.is_some() {
                b.act(drift);
            }
        }
        act::HAIL => {
            b.pos = b.pos.move_towards(middle.with_y(middle.y.max(b.home.y + 1.2)), 0.12);
            if (20..180).contains(&t) && t.is_multiple_of(16) {
                // 줄마다 빈자리 하나를 남긴다.
                let row = (t - 32) / 16;
                let width = a.east - a.west - 6.0;
                let along = a.west + 3.0 + width * row as f32 / 9.0;
                let x = if b.round.is_multiple_of(4) { along } else { a.west + a.east - along };
                let gap = (row * 2 + b.round) % 4;
                for lane in (0..4).filter(|&lane| lane != gap) {
                    // 가운데 한 줄은 수정 기둥으로 남아 대시로 깰 수 있다.
                    let size = if row == 4 { crystal::SEED } else { 0.95 };
                    a.rock(Vec3::new(x, 0.0, lane as f32 * 3.4 - 5.1), size, 55);
                }
            }
            if t > 215 {
                b.act(drift);
            }
        }
        act::SOB => {
            // 마무리에서는 한 번 더 운다.
            let waves = b.phase + 1;
            if (40..40 + waves * 42).contains(&t) && (t - 40).is_multiple_of(42) {
                let half = if (t - 40) / 42 % 2 == 1 { 0.5 } else { 0.0 };
                for n in 0..12 {
                    let dir = turned((n as f32 + half) * std::f32::consts::TAU / 12.0);
                    a.orb(b.pos.with_y(0.9), dir * 7.5, 0.45);
                }
            }
            // 물결 사이로 사람마다 머리 위에 큰 눈물이 떨어진다.
            if t > 40 && t < 40 + waves * 42 && (t - 40) % 42 == 21 {
                for at in a.prey.clone() {
                    a.rock(at, 0.9, 50);
                }
            }
            if t == 60 + waves * 42 {
                a.ring(b.pos.with_y(0.0), 9.0);
            }
            if t > 95 + waves * 42 {
                b.act(drift);
            }
        }
        act::GEARS => {
            clock::gears(b, a, prey);
            if t > 130 {
                b.act(drift);
            }
        }
        _ if b.act % 10 == act::THROW => {
            let things = THROWS[b.phase as usize];
            // 사람마다 돌아가며 머리 위로 던진다.
            if t % 22 == 12 && (t as usize / 22) < things.len() {
                let n = t as usize / 22;
                let at = a.prey[n % a.prey.len()].clamp(Vec3::new(a.west + 1.5, 0.0, -5.5), Vec3::new(a.east - 1.5, 9.0, 5.5));
                a.rock(at, things[n], 55);
            }
            if t > 22 * things.len() as u32 + 75 {
                b.act(drift);
            }
        }
        _ if b.act % 10 == act::GUARD => {
            b.pos = b.pos.move_towards(middle, 0.12);
            let (west, east) = (a.west + 3.0, a.east - 3.0);
            if t == 45 {
                match b.phase {
                    0 => [west, east].into_iter().for_each(|x| garden::pinwheel(a, x)),
                    1 => clock::plates(b, a),
                    2 => [west, east].into_iter().for_each(|x| crystal::mirror(a, x)),
                    // 마무리는 서로 다른 장치 둘을 함께 멈춰야 한다.
                    _ => {
                        garden::pinwheel(a, west);
                        crystal::mirror(a, east);
                    }
                }
            }
            // 거울을 멈추러 가는 사람을 하나씩 붙든다. 이때는 다른 공격을 하지 않는다.
            let buds = if b.phase == 2 { a.prey.len() as u32 } else { 0 };
            if t % 60 == 20 && (1..=buds).contains(&(t / 60)) {
                crystal::bud(a, t / 60 - 1);
            }
            if t > 75 + buds * 60 {
                b.act(drift);
            }
        }
        _ if b.act % 10 == act::CHANGE => {
            b.pos = b.pos.move_towards(middle, 0.1);
            if t > 95 {
                b.act(drift);
                // 단계의 첫 동작부터 차례로 보인다.
                b.round = 1;
            }
        }
        _ => {
            // 네 귀퉁이를 돌아 무대를 넓게 쓴다.
            let corner = b.round / 2 % 4;
            let (x, z) = [(6.0, -4.0), (-5.0, 0.5), (5.0, 0.0), (-6.0, -3.5)][corner as usize];
            let bob = (t as f32 * 0.08).sin() * 0.25;
            // 사슬은 도둑을 무대 가운데로 끌어당긴다.
            let goal = if high || b.chain.is_some() { middle } else { middle + Vec3::new(x, bob, z + 0.5) };
            b.pos = b.pos.move_towards(goal, if rage { 0.19 } else { 0.14 });
            // 두건이 벗겨진 뒤에는 떠다니면서도 훌쩍인다.
            if stage == 2 && t == act::SNIFF {
                crystal::fan(a, b.pos, prey, 3, 8.0);
            }
            if t > [70, 50, 45, 40][b.phase as usize] {
                let turns = TURNS[b.phase as usize];
                let guarded = high || a.count(PropKind::Plate) > 0;
                b.act(match turns[b.round as usize / 2 % turns.len()] {
                    act::GUARD if guarded => stage * 10 + act::THROW,
                    act::STOMP if b.chain.is_some() => act::GEARS,
                    unit @ (act::GUARD | act::THROW) => stage * 10 + unit,
                    next => next,
                });
            }
        }
    }
}

/// 물건을 건드렸을 때. 건드린 사람이 다치면 `true`.
pub(crate) fn touch(b: &mut Boss, a: &mut Arena, n: usize, how: Touch, who: usize) -> bool {
    match a.props[n].kind {
        PropKind::Bale | PropKind::Pinwheel => garden::touch(b, a, n, how, who),
        PropKind::Bomb | PropKind::Plate | PropKind::Gear => clock::touch(b, a, n, how, who),
        _ => crystal::touch(b, a, n, how, who),
    }
}

/// 자동 입력이 싸우며 풀 장치. 갈 자리와, 그쪽으로 쏘기만 하면 되는지.
pub(crate) fn aid(w: &World, i: usize, boss: &Boss) -> Option<(Vec3, bool)> {
    crystal::aid(w, i, boss).or_else(|| garden::aid(w, i, boss)).or_else(|| clock::aid(w, i, boss))
}

/// 지금 해야 할 일. 화면 아래에 뜬다.
pub(crate) fn hint(b: &Boss, props: &[Prop]) -> Option<&'static str> {
    let guards = || props.iter().filter(|p| p.kind.guards());
    if b.phase == 3 && guards().count() == 2 {
        return Some(if guards().any(|p| p.down > 0) { "남은 하나도 어서 멈춰라!" } else { "거울과 바람개비를 함께 멈춰라" });
    }
    crystal::hint(b, props).or_else(|| clock::hint(b, props)).or_else(|| garden::hint(b, props))
}

#[cfg(test)]
mod tests {
    use super::bot::{leap, line_up};
    use super::layout::*;
    use super::*;
    use crate::castle::walk;
    use crate::level::Look;
    use crate::rpg::{FLAME, GUST, TIDE};
    use crate::rooms::Bot;
    use crate::{DT, Input, RADIUS};

    fn heart(players: usize) -> World {
        let mut w = World::new(level());
        [GUST, FLAME, TIDE].into_iter().for_each(|weapon| w.party.own(weapon));
        w.party.cleared = vec![Place::Garden, Place::Clock, Place::Crystal];
        (0..players).for_each(|i| w.join(i));
        w
    }

    fn run(w: &mut World, seconds: u32) -> bool {
        let end = w.tick + seconds * 60;
        while w.finished.is_none() && w.tick < end {
            w.step([w.bot(0), w.bot(1)]);
        }
        w.finished.is_some()
    }

    fn at(w: &World) -> String {
        let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos.to_string()).collect();
        format!("{at:?} 보스 {:?}", w.level.floor.as_ref().unwrap().boss.as_ref().map(|b| b.hp))
    }

    /// 긴 층이라 여러 번 돌리는 시험은 나눠서 한꺼번에 돌린다.
    fn each<T: Sync, R: Send>(items: &[T], run: impl Fn(&T) -> R + Sync) -> Vec<R> {
        let run = &run;
        std::thread::scope(|s| {
            let parts: Vec<_> = items.chunks(items.len().div_ceil(8)).map(|part| s.spawn(move || part.iter().map(run).collect::<Vec<_>>())).collect();
            parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
        })
    }

    /// 한 번의 기절 수는 톱니와 만나는 박자에 따라 달라지므로 여러 박자의 평균을 본다.
    /// 눈의 둘레의 모퉁이에서 온 쪽으로 걸어 나가도 아래 바퀴의 길로 떨어지지 않는다.
    #[test]
    fn corners_of_the_eye_have_no_way_down() {
        for turn in 0..layout::TURNS {
            for w0 in [-4.0, 0.0, 4.0] {
                let mut w = heart(1);
                w.drain = false;
                w.level.enemies.clear();
                w.players[0].as_mut().unwrap().seat(round(turn, 4.0, w0, ledge(turn) + RADIUS), Vec3::X);
                for t in 0..240 {
                    let p = w.players[0].as_ref().unwrap();
                    let bot = Bot::new(&w, 0, p);
                    // 걷기만 해도, 뛰면서 가도 같다.
                    let input = Input { jump: t % 60 < 30, ..bot.walk(p.pos - heading(turn + 3) * 9.0) };
                    w.step([input, Input::default()]);
                    let low = w.players[0].as_ref().unwrap().pos.y;
                    assert!(low > ledge(turn), "{turn} {w0} {low}");
                }
            }
        }
    }

    fn finishes(players: usize) {
        let faints = each(&[0, 1, 2, 3, 4, 5, 6, 7], |late| {
            let mut w = heart(players);
            (w.tick, w.entered) = (late * 17, late * 17);
            assert!(run(&mut w, 600), "{players}인 {}", at(&w));
            println!("{players}인 {:.1}초, 추락 {}, 기절 {}", w.finished.unwrap() as f32 / 60.0, w.falls, w.faints);
            w.faints
        });
        assert!(faints.iter().sum::<u32>() < 8 * 3, "{faints:?}");
    }

    #[test]
    fn heart_can_be_finished_alone() {
        finishes(1);
    }

    #[test]
    fn heart_can_be_finished_together() {
        finishes(2);
    }

    /// 이정표가 방마다 몇 번부터인지.
    const CAMPS: [usize; 9] = [0, 3, 7, 12, 17, 18, 24, 29, 37];

    /// 이정표 `camp`에서 시작한다. 거기까지 오는 동안 켰을 것은 켜 둔다.
    fn from_camp(players: &[usize], camp: usize) -> World {
        let mut w = heart(0);
        w.level.floor_mut().camp = Some(camp);
        for (group, since) in [(YARD, 3), (LAMPS, 7), (RINGS, 7), (WINDOW, 14), (MEET, 18), (TOWERS, 22), (SOUTH, 23), (NORTH, 23)] {
            w.level.switches.iter_mut().filter(|s| s.group == group && camp >= since).for_each(|s| s.on_until = u32::MAX);
        }
        // 홀의 팔 끝에 있으면 그 팔의 문은 이미 열었다.
        for b in w.level.blocks.iter_mut().filter(|b| [4, 5].contains(&camp) && b.center.x < SHAFT && matches!(b.look, Look::Sealed(Element::Wind | Element::Fire))) {
            b.remove();
        }
        players.iter().for_each(|&i| w.join(i));
        w
    }

    /// `room`번 방을 지날 때까지 돌리고, `flip`의 틱에는 그 사람이 들어오거나 나간다. 방마다 걸린 초와 걸은 거리를 돌려준다.
    fn walk_on(w: &mut World, flip: Option<(u32, usize)>, room: usize, seconds: u32) -> Result<([f32; 9], f32), String> {
        let (mut spent, mut walked) = ([0.0; 9], 0.0);
        let end = w.tick + seconds * 60;
        while w.finished.is_none() && w.room() != Some(room) {
            if w.tick >= end {
                return Err(format!("{flip:?} {}번 방 {}", w.room().unwrap(), at(w)));
            }
            if let Some((_, i)) = flip.filter(|f| f.0 == w.tick) {
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
            }
            w.step([w.bot(0), w.bot(1)]);
            let steps = w.players.iter().flatten().map(|p| p.pos.distance(p.prev_pos)).filter(|&s| s < 1.0);
            walked += steps.fold(0.0, f32::max);
            spent[w.room().unwrap()] += DT;
        }
        Ok((spent, walked))
    }

    /// 방마다 이정표마다 시작해 그 방을 끝까지 지난다.
    fn every_camp(players: &[usize]) {
        let mut stuck = vec![];
        for camp in 0..CAMPS[8] {
            let room = CAMPS.iter().rposition(|&first| first <= camp).unwrap();
            let mut w = from_camp(players, camp);
            assert_eq!(w.room(), Some(room), "{camp}");
            match walk_on(&mut w, None, room + 1, 90) {
                Ok((spent, walked)) => println!("{players:?} 이정표 {camp}: {room}번 방 {:.0}초, {walked:.0}m, 떨어짐 {}, 기절 {}", spent[room], w.falls, w.faints),
                Err(at) => stuck.push(format!("이정표 {camp} {at}")),
            }
        }
        assert!(stuck.is_empty(), "{players:?} {stuck:#?}");
    }

    #[test]
    fn first_player_passes_every_room_from_every_camp() {
        every_camp(&[0]);
    }

    #[test]
    fn second_player_passes_every_room_from_every_camp() {
        every_camp(&[1]);
    }

    #[test]
    fn both_pass_every_room_from_every_camp() {
        every_camp(&[0, 1]);
    }

    #[test]
    fn walks_through_every_room() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = from_camp(players, 0);
            let (spent, walked) = walk_on(&mut w, None, 8, 400).unwrap();
            println!("{players:?} 방마다 {spent:.0?}초, 합 {:.0}초, 걸은 거리 {walked:.0}m, 떨어짐 {}, 기절 {}", spent.iter().sum::<f32>(), w.falls, w.faints);
            assert!(walked > 1200.0 && w.level.floor.as_ref().unwrap().visited[..8].iter().all(|&v| v));
        }
    }

    /// 방마다 여러 때에 한 사람이 들어오거나 나가도 그 방을 지난다.
    fn flips(players: &[usize], i: usize) {
        each(&[0, 7, 1, 6, 2, 5, 3, 4], |&room| {
            for tick in (60..2900).step_by(230) {
                walk_on(&mut from_camp(players, CAMPS[room]), Some((tick, i)), room + 1, 200).unwrap();
            }
        });
    }

    #[test]
    fn first_player_may_leave_any_time() {
        flips(&[0, 1], 0);
    }

    #[test]
    fn second_player_may_leave_any_time() {
        flips(&[0, 1], 1);
    }

    #[test]
    fn someone_may_join_any_time() {
        flips(&[0], 1);
        flips(&[1], 0);
    }

    /// 어느 순간에 끊어도 이어서 갈 수 있어야 한다. 사람 수가 바뀌어도 그렇다. 다음 방부터는 그 방에서 끊은 기록이 맡는다.
    fn no_save_leaves_you_stuck(players: usize) {
        let mut w = heart(players);
        let mut saves = vec![w.save()];
        while !run(&mut w, 2) {
            saves.push(w.save());
        }
        let numbers: Vec<usize> = (0..saves.len()).collect();
        let stuck = each(&numbers, |&n| {
            let mut again = World::new(level());
            assert!(again.restore(&saves[n]));
            let resumed = if n % 3 == 2 { 3 - players } else { players };
            (0..resumed).for_each(|i| again.join(i));
            let room = again.room().unwrap();
            walk_on(&mut again, None, room + 1, 240).err().map(|at| format!("{players}인 {}초 {resumed}인으로 {at}", n * 2))
        });
        let stuck: Vec<_> = stuck.into_iter().flatten().collect();
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    #[test]
    fn no_save_leaves_one_stuck() {
        no_save_leaves_you_stuck(1);
    }

    #[test]
    fn no_save_leaves_two_stuck() {
        no_save_leaves_you_stuck(2);
    }

    /// 숨은 다락은 물의 대롱이 있어야만 오른다.
    #[test]
    fn loft_needs_the_tide_wand() {
        for (weapon, reached) in [(GUST, false), (TIDE, true)] {
            let mut w = heart(1);
            w.level.enemies.clear();
            w.heroes[0].weapon = weapon;
            let (low, high) = (Vec3::new(4.8, 1.35, -4.8), Vec3::new(7.6, 3.55, -4.8));
            let mut top: f32 = 0.0;
            for _ in 0..60 * 20 {
                let p = w.players[0].as_ref().unwrap();
                let (at, feet) = (p.pos, p.pos.y - RADIUS);
                let on = |step: Vec3| feet > step.y - 0.1 && (at - step).with_y(0.0).length() < 1.7;
                let middle = Vec3::Y * 0.35;
                let grown = |step: Vec3| w.level.blocks.iter().any(|b| b.look == Look::Found && b.center.distance(step - middle) < 0.1);
                let input = if feet > LOFT - 0.1 {
                    Input { jump: p.vel.y > 0.0, stick: walk(&w, 0, Vec3::new(14.0, 0.0, -5.4)), ..Default::default() }
                } else if !grown(low) || on(low) && !grown(high) {
                    let from = if grown(low) { low } else { Vec3::new(2.4, 0.0, -4.8) };
                    let target = if grown(low) { high - middle } else { low - middle };
                    let (stick, aimed) = line_up(&w, 0, from, target);
                    Input { stick, attack: aimed, jump: aimed && grown(low), ..Default::default() }
                } else if on(low) || p.ground.is_none() && at.x > 5.0 && at.x < 7.0 {
                    leap(&w, 0, high)
                } else if on(high) || feet > 3.0 {
                    leap(&w, 0, Vec3::new(11.0, LOFT, -5.0))
                } else {
                    leap(&w, 0, low)
                };
                w.step([input, Input::default()]);
                top = top.max(if w.players[0].as_ref().unwrap().ground.is_some() { feet } else { 0.0 });
            }
            assert_eq!(top > LOFT - 0.2, reached, "{top} {}", at(&w));
        }
    }

    /// 승강기가 내려올 때 밑에 있어도 바닥으로 빠지지 않는다.
    #[test]
    fn lift_does_not_bury_anyone() {
        let mut w = heart(1);
        for spot in [Vec3::new(54.8, 0.5, 0.6), Vec3::new(52.6, 0.5, -4.6), Vec3::new(56.0, 0.5, 0.0)] {
            let spot = spot + Vec3::X * OLD;
            w.players[0].as_mut().unwrap().pos = spot;
            (0..900).for_each(|_| w.step([Input::default(); 2]));
            assert!(w.falls == 0 && w.players[0].as_ref().unwrap().pos.y > 0.4, "{spot} {}", at(&w));
        }
    }

    use crate::boss::tests::arena;

    fn thief(w: &mut World) -> &mut Boss {
        w.level.floor_mut().boss.as_mut().unwrap()
    }

    /// `phase`단계에서 막 `act`를 시작한 세상. 사람들은 다치지 않고 서쪽에 서 있다.
    fn stage(phase: u32, act: u32, who: &[usize]) -> World {
        let mut w = arena(Place::Heart, 0, who);
        for (i, p) in w.players.iter_mut().enumerate() {
            if let Some(p) = p {
                (p.pos, p.invulnerable) = (Vec3::new(ARENA + 6.0, 0.5, 4.0 - 2.0 * i as f32), 10000);
            }
        }
        w.step([Input::default(); 2]);
        let b = thief(&mut w);
        b.hp = b.max * [0.9, 0.6, 0.3, 0.15][phase as usize];
        (b.phase, b.round, b.shield) = (phase, 2, 0);
        b.act(act);
        w
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([Input::default(); 2]));
    }

    fn at_prop(w: &World, kind: PropKind) -> Vec<Vec3> {
        w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == kind).map(|p| p.pos).collect()
    }

    /// 던진 것은 단계마다 다른 물건이 되고, 마무리에는 셋이 모두 나온다.
    #[test]
    fn thrown_things_can_be_given_back() {
        use PropKind::{Bale, Bomb, Pillar};
        for (phase, kinds) in [(0, &[Bale][..]), (1, &[Bomb]), (2, &[Pillar]), (3, &[Bale, Bomb, Pillar])] {
            let mut w = stage(phase, phase.min(2) * 10 + act::THROW, &[0]);
            wait(&mut w, 215);
            for kind in [Bale, Bomb, Pillar] {
                assert_eq!(!at_prop(&w, kind).is_empty(), kinds.contains(&kind), "{phase} {kind:?}");
            }
            for &kind in kinds {
                // 저마다 다른 능력으로 되돌려준다. 대시는 셋 모두에 듣는다.
                let n = w.level.floor_mut().props.iter().position(|p| p.kind == kind && p.flung.is_none()).unwrap();
                w.touch(n, Touch::Dash, 1);
                assert!(w.level.floor_mut().props[n].flung.is_some(), "{kind:?}");
            }
            let hp = thief(&mut w).hp;
            wait(&mut w, 60);
            assert!(thief(&mut w).hp < hp && thief(&mut w).dazed > 0, "{phase}");
        }
    }

    #[test]
    fn hail_leaves_a_row_of_pillars() {
        let mut w = stage(2, act::HAIL, &[0]);
        wait(&mut w, 200);
        assert_eq!(at_prop(&w, PropKind::Pillar).len(), 3);
    }

    /// 마무리의 바람개비와 거울을 `gap`틱 사이로 멈추면 보호가 풀리는지.
    fn breaks(who: &[usize], gap: u32) -> bool {
        let mut w = stage(3, 20 + act::GUARD, who);
        wait(&mut w, 50);
        let shoot = |w: &mut World, kind, who: usize| {
            let at = at_prop(w, kind)[0];
            (0..5).for_each(|_| {
                w.shoot_prop(at, 0.3, 10.0, None, who);
            });
        };
        assert!(thief(&mut w).guard);
        shoot(&mut w, PropKind::Pinwheel, who[0]);
        for _ in 0..gap {
            thief(&mut w).ticks = 50;
            wait(&mut w, 1);
        }
        assert!(thief(&mut w).guard);
        shoot(&mut w, PropKind::Mirror, *who.last().unwrap());
        !thief(&mut w).guard && thief(&mut w).dazed > 0
    }

    #[test]
    fn the_last_guard_needs_two_different_devices() {
        for (who, gap, broke) in [(&[0][..], 600, true), (&[1], 600, true), (&[0, 1], 150, true), (&[0, 1], 220, false)] {
            assert_eq!(breaks(who, gap), broke, "{who:?} {gap}");
        }
    }

    /// 사슬에 묶이면 뛰지 않고 톱니를 굴리며, 둘이면 곧 풀리고 혼자면 오래 버틴다.
    #[test]
    fn a_chained_thief_rolls_gears_instead_of_stomping() {
        for (who, long) in [(&[0][..], true), (&[1], true), (&[0, 1], false)] {
            let mut w = stage(1, 10 + act::GUARD, who);
            wait(&mut w, 50);
            assert!(thief(&mut w).guard);
            let plate = at_prop(&w, PropKind::Plate)[0];
            w.players[who[0]].as_mut().unwrap().pos = plate + Vec3::Y * 0.4;
            wait(&mut w, 3);
            let b = thief(&mut w);
            assert!(b.chain.is_some() && !b.guard);
            // 다음 차례를 찍기로 맞춘다.
            (b.act, b.ticks, b.round) = (10 + act::DRIFT, 49, 7);
            wait(&mut w, 3);
            assert_eq!(thief(&mut w).act, act::GEARS, "{who:?}");
            w.players[who[0]].as_mut().unwrap().pos = Vec3::new(ARENA + 6.0, 0.5, 2.0);
            wait(&mut w, 60);
            assert_eq!(thief(&mut w).chain.is_some(), long, "{who:?}");
        }
    }

    /// 장치를 하나도 풀지 않고 보스만 맞혀도 끝난다. 도움말은 늘 화면에 들어간다.
    #[test]
    fn plain_bubbles_always_win_in_the_end() {
        let mut w = stage(0, act::DRIFT, &[0]);
        let mut seen = std::collections::BTreeSet::new();
        for tick in 0..60 * 400 {
            wait(&mut w, 1);
            w.players[0].as_mut().unwrap().invulnerable = 100;
            let at = thief(&mut w).pos;
            if tick % 20 == 0 {
                w.strike_boss(10.0, None, at);
            }
            let floor = w.level.floor_mut();
            let b = floor.boss.as_ref().unwrap();
            if b.hp <= 0.0 {
                assert_eq!(seen.into_iter().collect::<Vec<_>>(), [0, 1, 2, 3]);
                return;
            }
            seen.insert(b.phase);
            assert!(b.hint(&floor.props).is_none_or(|h| h.chars().count() <= 22));
        }
        panic!("이기지 못했다 {}", at(&w));
    }

    /// 바람개비를 멈춰 둔 동안 거울이 저절로 사라지면 그것으로 풀린다.
    #[test]
    fn the_last_guard_falls_when_only_stopped_devices_are_left() {
        let mut w = stage(3, 20 + act::GUARD, &[0]);
        wait(&mut w, 50);
        for p in &mut w.level.floor_mut().props {
            if p.kind == PropKind::Mirror {
                p.ticks = p.life - 100;
            }
        }
        let n = w.level.floor_mut().props.iter().position(|p| p.kind == PropKind::Pinwheel).unwrap();
        w.touch(n, Touch::Dash, 0);
        wait(&mut w, 60);
        assert!(thief(&mut w).guard);
        wait(&mut w, 45);
        assert!(!thief(&mut w).guard && thief(&mut w).dazed > 0);
    }
}
