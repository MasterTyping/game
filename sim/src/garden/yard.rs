//! 정원의 앞마당. 타고 오르는 울타리 성이고, 방의 문이 모두 여기에 있다. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이다.

use std::f32::consts::TAU;

use glam::{Quat, Vec2, Vec3};

use super::TREE;
use crate::camera::{FOLLOW, Shot, View, Way};
use crate::castle::{Door, HEDGE, Place, Wind};
use crate::level::{Block, EnemyKind, Hook, Lesson, Level, Look, Sign};
use crate::rooms::{Bot, sign_to};
use crate::rpg::{Element, FAN, HOPPER, Ware};
use crate::{Input, RADIUS};

pub(super) const WIDE: f32 = 96.0;
const DEEP: [f32; 2] = [-8.0, 26.0];
/// 남쪽 뜰의 무너진 화단 둘: 서쪽 끝, 동쪽 끝, 북쪽 끝, 남쪽 끝, 윗면.
pub const MOUNDS: [[f32; 5]; 2] = [[24.0, 34.0, 13.0, 21.0, 1.7], [62.0, 72.0, 13.0, 21.0, 1.7]];
/// 뜰 한가운데의 마른 물터: 가운데와, 둘레와 평평한 바닥의 반지름, 깊이. 모형은 `assets/dressing/yard.py`의 것이다.
pub const BASIN: (Vec3, [f32; 2], f32) = (Vec3::new(48.0, 0.0, 13.0), [9.0, 6.0], 1.5);
/// 마른 분수의 반지름과, 물터의 바닥에서 잰 윗면.
const FOUNTAIN: [f32; 2] = [1.5, 2.5];
/// 뜰의 양 끝에서 물터를 마주 보고 휘어 오른 단: 물터에서 잰 비탈의 처음과 끝, 높이. 각(도)은 팔의 축에서 남쪽으로 잰다. 모형은 `assets/dressing/yard.py`의 것이다.
pub const TERRACE: ([f32; 2], f32, [f32; 2]) = ([28.3, 32.0], 1.2, [-7.0, 23.0]);
/// 단 위에 남은 기둥 밑동: 물터에서 잰 거리와 각, 높이. 동쪽과 서쪽에 차례로 넷씩이다.
pub const STUMPS: [[(f32, f32, f32); 4]; 2] = [[(41.0, 0.0, 1.2), (41.0, 7.0, 0.7), (41.0, 14.0, 1.5), (35.0, 19.5, 0.5)], [(41.0, 0.5, 0.6), (41.0, 7.5, 1.4), (41.0, 14.5, 0.8), (35.5, 19.0, 1.1)]];
/// 성의 앞면. 땅의 문은 여기에 나 있다.
const FRONT: f32 = -2.0;
/// 나무, 풀밭, 엉겅퀴밭, 풍차로 들어가는 문과 나오는 문이 번갈아 있고, 마지막은 성벽의 문이다.
pub const DOORS: [Vec3; 9] = {
    let v = Vec3::new;
    [v(71.0, 24.0, -6.0), v(77.0, 24.0, -6.0), v(90.5, 29.5, -6.0), v(85.5, 29.5, -6.0), v(17.5, 0.0, -1.0), v(42.0, 0.0, -1.0), v(10.0, 24.0, -6.0), v(58.0, 0.0, -1.0), v(74.0, 0.0, -1.0)]
};
/// 둘째 승강기가 멈추는 x.
const LIFTS: [f32; 2] = [36.0, 79.8];
/// 밑에 선 사람이 끼지 않게 승강기는 땅까지 내려오지 않는다.
const LOW: f32 = 2.0;

pub(super) fn build(l: &mut Level) {
    let v = Vec3::new;
    let [north, south] = DEEP;
    basin(l);
    terraces(l);
    l.fence([0.0, WIDE], DEEP, [12.0, 12.0, 12.0, HEDGE]);
    let mut tower = |west: f32, east: f32, [low, high]: [f32; 2]| l.wall(v(west, low, north), v(east, high, FRONT), Look::Prop);
    // 서쪽 탑, 굴뚝 밑의 벽감 지붕, 성 아랫단, 동쪽 탑
    tower(5.4, 21.4, [0.0, 24.0]);
    tower(21.4, 26.0, [4.0, 12.0]);
    tower(26.0, 66.6, [0.0, 12.0]);
    tower(66.6, 82.0, [0.0, 24.0]);
    // 굴뚝의 바깥벽은 매달려 있어 그 밑으로 걸어 들어간다.
    tower(26.0, 27.0, [15.0, 24.0]);
    tower(61.0, 62.0, [15.0, 24.0]);
    l.rough(21.4, 1.0, [12.0, 23.3], [north, FRONT]);
    l.rough(26.0, -1.0, [15.0, 24.0], [north, FRONT]);
    l.rough(62.0, 1.0, [15.0, 24.0], [north, FRONT]);
    l.rough(66.6, -1.0, [12.0, 23.3], [north, FRONT]);
    // 동쪽 테라스와, 고리가 있어야 닿는 종루
    l.slab(v(88.0, 29.5, -5.0), Vec2::new(10.0, 6.0), Look::Prop);
    l.slab(v(48.0, 31.0, -5.0), Vec2::new(8.0, 6.0), Look::Prop);
    l.hooks.push(Hook { pos: v(56.0, 32.5, -5.0), group: None });

    for (x, high) in LIFTS.into_iter().zip([12.0, 24.0]) {
        l.mover(v(x, LOW, 0.0), v(x, high, 0.0), Vec2::splat(4.0), high / 2.0 + 1.0, 0.0);
    }
    // 둘째 승강기는 나무를 다녀온 뒤에 나온다. 그 전에는 굴뚝을 올라야 한다.
    l.floor_mut().movers.last_mut().expect("방금 넣었다").group = Some(TREE);

    for [west, east, north, south, top] in MOUNDS {
        l.wall(v(west, 0.0, north), v(east, top, south), Look::Stage);
    }

    // 바람과 불의 봉인. 원소를 얻고 돌아오면 열린다.
    l.seal(v(21.4, 0.0, -2.8), v(26.0, 4.0, -2.2), Element::Wind);
    for x in [86.0, 93.0] {
        l.wall(v(x, 0.0, north), v(x + 0.6, 3.2, -3.4), Look::Prop);
    }
    // 지붕은 장화를 신거나 두 번 뛰어야 오른다.
    l.wall(v(86.0, 3.2, north), v(93.6, 3.8, -3.4), Look::Prop);
    l.seal(v(86.6, 0.0, -4.2), v(93.0, 3.2, -3.6), Element::Fire);

    // 엉겅퀴밭의 문을 두르는 낮은 산울타리
    for (from, to) in [((14.2, 3.0), (20.8, 3.4)), ((14.2, FRONT), (14.6, 0.6)), ((20.4, FRONT), (20.8, 0.6))] {
        l.wall(v(from.0, 0.0, from.1), v(to.0, 0.8, to.1), Look::Hedge);
    }

    for (at, big) in [(v(28.0, 0.8, 5.0), false), (v(23.7, 0.8, -6.0), true), (v(89.8, 0.8, -6.0), true), (v(56.0, 12.8, -6.0), false), (v(50.0, 31.8, -5.0), true), (BASIN.0 + Vec3::Y * 1.8, false)] {
        l.add_fruit(at, big);
    }
    for at in [v(52.0, 0.6, 2.2), v(63.0, 0.6, 5.5)] {
        l.add_enemy(EnemyKind::Chaser, at, Vec3::Z);
    }
    let ahead = v(1.0, 0.0, -1.0).normalize();
    sign_to(l, Lesson::Shoot, v(9.0, 5.6, 1.5), ahead);
    sign_to(l, Lesson::WallKick, v(60.8, 17.6, -5.0), Vec3::X);
    sign_to(l, Lesson::DoubleJump, v(75.5, 29.5, -8.5), ahead);
    l.signs.push(Sign { lesson: Lesson::Glide, player: 1, pos: v(2.7, 5.6, -6.8), across: Vec3::X });

    // 갱에서는 옆에서 보며 깊이를 맞춰 준다. 화면은 갱 앞의 바닥에서 먼저 돈다.
    for [west, east] in [[21.4, 29.0], [56.0, 66.6]] {
        l.zone(v(west, 11.5, north), v(east, 25.0, FRONT), View::side(Vec3::NEG_Z, Vec3::NEG_Z * 5.0));
    }
    // 성 위의 길은 등 뒤에서, 두 탑의 위는 문과 다음 단이 함께 보이게 비스듬히 본다.
    l.zone(v(41.0, 11.5, north), v(56.0, 23.0, FRONT + 0.5), View::behind(Vec3::X));
    l.zone(v(66.6, 23.5, north), v(WIDE + 1.0, 60.0, FRONT + 0.5), View::follow(ahead));
    l.zone(v(-1.0, 23.5, north), v(21.4, 60.0, FRONT + 0.5), View::follow(v(-1.0, 0.0, -1.0).normalize()));
    // 테라스에서 뜰로 뛰어내릴 때는 내려설 자리를 본다.
    l.zone(v(83.0, 9.0, FRONT + 0.5), v(WIDE + 1.0, 29.0, south), View::fall(Vec3::NEG_Z));
    // 물터에서는 물러난 화면이 두 팔에 안긴 뜰과 모여드는 바람을 한눈에 담는다.
    let (at, [rim, _], _) = BASIN;
    l.shot(at - v(rim, 3.0, rim), at + v(rim, 7.0, rim), View::Chase { way: Way::Line(Vec3::NEG_Z), shot: Shot { back: 17.0, up: 12.0, ahead: 8.0, aim: 1.2, lens: 58.0, solid: false } });
    // 땅에서는 성을 가운데 두고 돈다. 끝에서는 갈 길이 앞에 놓이고, 가운데에서는 문이 마주 보인다.
    l.zone(v(-1.0, -20.0, north), v(WIDE + 1.0, 60.0, south), View::Chase { way: Way::Round { axis: v(48.0, 0.0, -24.0), turn: 0.0 }, shot: Shot { back: 11.5, up: 5.5, lens: 60.0, ..FOLLOW } });
    for x in [-0.5, WIDE + 0.5] {
        l.lower(v(x, 1.0, 0.0), HEDGE);
    }
    // 첫눈에 서쪽 팔에서 동쪽 팔까지 훑어, 뜰이 두 팔에 안긴 모양과 문이 놓인 자리를 보인다.
    l.floor_mut().reveals.push((0, View::glide([v(30.0, 13.0, 38.0), v(58.0, 19.0, 46.0)], [v(0.0, 7.0, 3.0), v(86.0, 10.0, -2.0)])));

    l.floor_mut().doors.push(Door { to: Place::Rooms, pos: v(31.0, 0.0, -1.0), hidden: None });
    // 숨은 문 앞에서 동전 둘이 벽을 가리킨다.
    l.hidden_shop(v(10.0, 0.0, -0.9), &[(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Weapon(FAN), 6), (Ware::Weapon(HOPPER), 8)]);
    let floor = l.floor_mut();
    // 활공하는 새는 이 바람으로 서쪽 탑에 바로 오른다.
    floor.winds.push(Wind { pos: v(2.7, 0.0, -5.0), radius: 2.0, height: 27.0, group: None, on: false, anyone: false });
    let coins = [(10.0, 0.7, 1.2, 1), (10.0, 0.7, 2.6, 1), (13.0, 25.0, -4.0, 2), (23.7, 18.0, -5.0, 1), (22.9, 1.0, -5.0, 2), (36.0, 8.0, 0.0, 1), (44.0, 13.0, -5.0, 3), (64.3, 19.0, -5.0, 1), (45.5, 32.0, -5.0, 3), (84.0, 25.5, -5.0, 1), (88.4, 1.0, -5.0, 2), (89.0, 4.6, -5.6, 2), (29.0, 2.7, 17.0, 1), (44.0, -0.8, 15.0, 2), (67.0, 2.7, 17.0, 1)];
    floor.coins.extend(coins.into_iter().flat_map(|(x, y, z, count)| (0..count).map(move |n| v(x + n as f32 * 1.6, y, z))));
    floor.camps.extend([v(3.0, 0.0, 4.0), v(39.5, 0.0, 3.0), v(50.0, 12.0, -5.0), v(80.0, 24.0, -5.0), v(87.6, 29.5, -5.0), v(67.0, 0.0, 3.0), v(16.0, 24.0, -6.0)]);
}

/// 둥근 물터를 비운 뜰의 바닥. 둘레의 비탈은 어디서나 걸어서 오르내린다.
fn basin(l: &mut Level) {
    let (at, [rim, flat], deep) = BASIN;
    let [north, south] = DEEP;
    for (x, z) in [([0.0, WIDE], [north, at.z - rim]), ([0.0, at.x - rim], [at.z - rim, at.z + rim]), ([at.x + rim, WIDE], [at.z - rim, at.z + rim]), ([0.0, WIDE], [at.z + rim, south])] {
        l.ground(x, z);
    }
    let lean = (deep / (rim - flat)).atan();
    for n in 0..16 {
        let turn = Quat::from_rotation_y(n as f32 * TAU / 16.0);
        let mut slab = |mid: Vec3, [long, high]: [f32; 2], rot: Quat| {
            let wide = (mid.x + long) * (TAU / 32.0).tan();
            l.blocks.push(Block { center: at + turn * (mid - rot * Vec3::Y * high), half: Vec3::new(long, high, wide), rot: turn * rot, look: Look::Stage });
        };
        // 네모난 구멍의 모서리를 메우는 둘레의 포석과, 바닥으로 기운 비탈
        slab(Vec3::X * (rim + 1.95), [1.95, 1.0], Quat::IDENTITY);
        slab(Vec3::new((rim + flat) / 2.0, -deep / 2.0, 0.0), [(rim - flat) / 2.0 / lean.cos(), 0.5], Quat::from_rotation_z(lean));
    }
    l.wall(at - Vec3::new(flat + 1.0, deep + 1.0, flat + 1.0), at + Vec3::new(flat + 1.0, -deep, flat + 1.0), Look::Stage);
    let [r, high] = FOUNTAIN;
    for n in 0..2 {
        let half = Vec3::new(r * 0.92, high / 2.0, r * 0.92);
        l.blocks.push(Block { center: at + Vec3::Y * (high / 2.0 - deep), half, rot: Quat::from_rotation_y(n as f32 * TAU / 8.0), look: Look::Stage });
    }
}

/// 물터에서 바깥으로 `r`, 팔의 축에서 남쪽으로 `a`도 간 자리. `side`가 0이면 동쪽, 1이면 서쪽이다.
pub fn terrace(side: usize, r: f32, a: f32) -> (Vec3, Quat) {
    let turn = Quat::from_rotation_y(if side == 0 { -a.to_radians() } else { std::f32::consts::PI + a.to_radians() });
    (BASIN.0 + turn * Vec3::X * r, turn)
}

/// 뜰의 양 끝은 객석처럼 휘어 오른다. 비탈은 어디서나 걸어서 오르내린다.
fn terraces(l: &mut Level) {
    let ([low, high], top, [from, to]) = TERRACE;
    let lean = (top / (high - low)).atan();
    for side in 0..2 {
        for n in 0..6 {
            let wide = (to - from) / 6.0;
            let half = |r: f32| r * (wide / 2.0).to_radians().tan();
            let mut slab = |r: f32, y: f32, [long, thick]: [f32; 2], out: f32, tilt: Quat| {
                let (at, turn) = terrace(side, r, from + (n as f32 + 0.5) * wide);
                l.blocks.push(Block { center: at + Vec3::Y * y - turn * tilt * Vec3::Y * thick, half: Vec3::new(long, thick, half(out)), rot: turn * tilt, look: Look::Stage });
            };
            slab((low + high) / 2.0, top / 2.0, [(high - low) / 2.0 / lean.cos(), 0.5], high, Quat::from_rotation_z(lean));
            // 윗면은 울타리에 닿기 전에 끊고, 남는 모퉁이는 네모난 바닥이 메운다.
            let (across, out) = (from + (n as f32 + 0.5) * wide, (wide / 2.0).to_radians().tan());
            let (sin, cos) = across.to_radians().sin_cos();
            let far = ((WIDE / 2.0 - 0.05) / (cos + sin.abs() * out)).min((DEEP[1] - BASIN.0.z - 0.05) / (sin + cos * out).max(0.01));
            slab((high + far) / 2.0, top, [(far - high) / 2.0, top / 2.0], far, Quat::IDENTITY);
        }
        let [west, east] = [[BASIN.0.x + high, WIDE], [0.0, BASIN.0.x - high]][side];
        l.wall(Vec3::new(west, 0.0, BASIN.0.z + high * from.to_radians().sin()), Vec3::new(east, top, DEEP[1]), Look::Stage);
        for (r, a, tall) in STUMPS[side] {
            let (at, rot) = terrace(side, r, a);
            l.blocks.push(Block { center: at + Vec3::Y * (top + tall / 2.0), half: Vec3::new(0.55, tall / 2.0, 0.55), rot, look: Look::Stage });
        }
    }
}

/// 앞마당의 문 `to`까지 가는 자동 입력. 지금 선 높이만 보고 다음 단을 고른다.
pub(super) fn bot(bot: &Bot, to: Vec3) -> Input {
    let (p, lane) = (bot.p, bot.lane);
    let (x, y) = (p.pos.x, bot.feet().y);
    let shoot = |input: Input| Input { attack: crate::castle::sees_enemy(bot.w, bot.i), ..input };
    if to.y < 1.0 {
        // 남쪽으로 뛰어내려 성 앞을 가로지른다. 승강기는 비켜 간다.
        let far = (to.x - x).abs() > 3.0;
        return match y {
            0.5.. if p.pos.z < 2.4 => bot.walk(Vec3::new(x, 0.0, 6.0)),
            _ => shoot(bot.go(to.x, 0.0, if far { 3.0 + lane * 0.5 } else { to.z })),
        };
    }
    let lift = |n: usize, high: f32| {
        let top = |later: u32| bot.w.level.floor.as_ref().expect("앞마당이다").movers[n].at(bot.w.tick + later).y + 0.35;
        let at = LIFTS[n];
        let aboard = (x - at).abs() < 2.4 && p.pos.z.abs() < 2.4 && y > 1.0;
        if aboard {
            let off = top(0) > high - 0.3;
            let goal = Vec3::new(at, high, if off { -4.5 } else { 0.0 });
            return Input { jump: bot.hop(off && p.pos.z > FRONT - 0.4), ..bot.walk(goal) };
        }
        let low = top(0) < 2.5 && top(24) < 2.5;
        let input = bot.go(at + lane * 0.8, 0.0, if low { 0.0 } else { 3.2 });
        Input { jump: input.jump || bot.hop(low && p.pos.z < 3.6 && (x - at).abs() < 1.6), ..input }
    };
    match y {
        // 성 앞의 땅과 승강기 위
        ..24.1 if p.pos.z > FRONT - 0.2 => {
            if to.x > 60.0 && bot.on(TREE) { lift(1, 24.0) } else { lift(0, 12.0) }
        }
        // 테라스 밑의 땅에서는 앞으로 나온다.
        ..23.0 if x > 82.2 => bot.walk(Vec3::new(84.0, 0.0, 4.0)),
        // 굴뚝 안
        11.5..24.6 if (21.6..25.8).contains(&x) && y < 23.9 && to.x < 20.0 => bot.climb(1.0),
        11.5..24.6 if (62.1..66.4).contains(&x) && y < 23.9 && to.x > 60.0 => bot.climb(1.0),
        11.0..23.0 => {
            let shaft = if to.x < 20.0 { 23.7 } else { 64.3 };
            bot.go(shaft, 12.0, -5.0 + lane)
        }
        // 동쪽 테라스는 두 번 뛰어 오른다.
        _ if to.y > 25.0 && y < 29.0 => {
            // 테라스의 밑으로 들어가지 않게 발이 턱을 넘은 다음에 건너간다.
            let ready = x > 80.6 && p.pos.z < -3.0;
            Input { jump: twice(bot, ready, to.y), ..bot.walk(Vec3::new(if y > to.y - 0.1 { 87.0 } else { 81.2 }, to.y, -5.0 + lane)) }
        }
        _ => bot.go(to.x, to.y, to.z + 1.0),
    }
}

/// 땅에서 `now`면 뛰고, 다 오르고도 발이 `high`보다 낮으면 한 번 더 뛴다.
pub(super) fn twice(bot: &Bot, now: bool, high: f32) -> bool {
    let p = bot.p;
    if p.ground.is_none() && p.vel.y <= 0.0 { !p.held.jump && p.air_jump && p.pos.y - RADIUS < high } else { bot.hop(now) }
}

