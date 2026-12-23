//! 정원의 쌍둥이 나선 나무. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이다. 이미 2단 점프를 하므로 위로 갈수록 단을 더 높였다.

use glam::{Vec2, Vec3};

use super::TREE;
use crate::camera::View;
use crate::castle::{HEDGE, Wind, sees_enemy};
use crate::level::{EnemyKind, Lesson, Level, Look, Sign};
use crate::rooms::{Bot, bell, plate, slide};
use crate::rpg::BOULDER;
use crate::{Input, RADIUS, World};

pub(super) const WIDE: f32 = 48.0;
const DEEP: [f32; 2] = [-24.0, 24.0];
/// 줄기의 가운데. 아래의 자리는 모두 여기서부터 잰다.
const AXIS: f32 = 24.0;
/// 들어서는 자리와 나오는 쪽.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(AXIS, 0.0, 20.0), Vec3::NEG_Z);
/// 끝난 뒤 앞마당으로 나가는 문의 자리와 나오는 쪽. 나무 꼭대기에 있다.
pub(super) const LEAVE: (Vec3, Vec3) = (Vec3::new(AXIS + 3.0, 50.0, -4.4), Vec3::Z);

/// 줄기를 돌며 깨우는 봉오리 셋.
const BUDS: usize = TREE + 1;
const CHIME: usize = TREE + 2;
/// 두 계단이 서로의 가지를 내민다. 발판은 남쪽 계단, 종은 북쪽 계단에 있다.
const PAD: usize = TREE + 3;
const CALL: usize = TREE + 4;
const PAD_HIGH: usize = TREE + 5;
/// 밟고 있는 동안 양쪽 꼭대기 앞에 디딤돌이 나온다.
const BOW: [usize; 2] = [TREE + 6, TREE + 7];

const BUD_SPOTS: [Vec3; 3] = [Vec3::new(-5.8, 2.0, 0.0), Vec3::new(0.0, 2.0, -5.8), Vec3::new(5.8, 2.0, 0.0)];
const CHIME_SPOT: Vec3 = Vec3::new(-3.0, 37.3, -9.0);

/// 가지의 윗면 가운데와 폭. 남쪽 계단이 앞에, 북쪽 계단이 뒤에 온다.
const SPOTS: [(Vec3, Vec2); 19] = [
    (Vec3::new(0.0, 0.0, 20.5), Vec2::new(48.0, 48.0)),
    (Vec3::new(0.0, 5.2, 15.0), Vec2::new(8.0, 6.0)),
    (Vec3::new(10.0, 9.0, 11.0), Vec2::new(7.0, 7.0)),
    (Vec3::new(16.5, 9.0, 6.3), Vec2::new(5.0, 4.6)),
    (Vec3::new(16.0, 17.0, 0.0), Vec2::new(8.0, 8.0)),
    (Vec3::new(11.0, 22.5, -11.0), Vec2::new(7.0, 7.0)),
    (Vec3::new(0.0, 23.0, -15.0), Vec2::new(7.0, 6.0)),
    (Vec3::new(-11.5, 28.0, -11.0), Vec2::new(8.0, 7.0)),
    (Vec3::new(-16.0, 28.0, 3.0), Vec2::new(8.0, 9.0)),
    (Vec3::new(-13.0, 35.0, 13.0), Vec2::new(8.0, 7.0)),
    (Vec3::new(1.0, 35.0, 16.0), Vec2::new(6.0, 6.0)),
    (Vec3::new(12.0, 39.0, 12.0), Vec2::new(6.0, 6.0)),
    (Vec3::new(17.0, 43.0, 0.0), Vec2::new(7.0, 7.0)),
    (Vec3::new(10.0, 46.5, 0.0), Vec2::new(4.0, 6.0)),
    (Vec3::new(0.0, 50.0, 0.0), Vec2::new(12.0, 12.0)),
    (Vec3::new(-16.0, 35.0, 1.0), Vec2::new(6.0, 6.0)),
    (Vec3::new(-13.0, 39.0, -11.0), Vec2::new(6.0, 6.0)),
    (Vec3::new(0.0, 43.0, -15.0), Vec2::new(7.0, 7.0)),
    (Vec3::new(0.0, 46.5, -9.0), Vec2::new(6.0, 3.4)),
];
const GROUND: usize = 0;
const ROOT: usize = 1;
const SHAFT: usize = 3;
const EAST: usize = 4;
const SWAY: usize = 6;
const REST: usize = 8;
const FORTH: usize = 9;
const SOUTH: [usize; 4] = [10, 11, 12, 13];
const TOP: usize = 14;
const NORTH: [usize; 4] = [15, 16, 17, 18];
/// 흙의 대롱이 있는 선반.
const SHELF: Vec3 = Vec3::new(20.0, 30.0, 14.0);

/// `at`은 방의 서쪽 끝 x다.
pub(super) fn build(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + AXIS + x, y, z);
    let shift = Vec3::X * (at + AXIS);
    // 카메라가 나무 바깥을 돌므로 네 면 모두 낮은 울타리다.
    l.chamber([at, at + WIDE], DEEP, [HEDGE; 4]);
    l.wall(v(-5.0, 0.0, -5.0), v(5.0, 49.3, 5.0), Look::Prop);
    // 늘 있는 가지와 줄기 속에 숨은 가지. 숨은 가지는 같은 번호가 켜지면 나온다.
    for (n, group) in [(ROOT, Some(BUDS)), (2, None), (SHAFT, None), (EAST, None), (5, None), (7, None), (REST, None), (FORTH, None), (SOUTH[0], Some(CHIME)), (SOUTH[1], Some(CALL)), (SOUTH[2], None), (TOP, None), (NORTH[0], Some(CHIME)), (NORTH[1], Some(PAD)), (NORTH[2], Some(PAD_HIGH))] {
        let (top, wide) = SPOTS[n];
        match group {
            None => _ = l.slab(top + shift, wide, Look::Prop),
            Some(group) => {
                let block = l.slab(top.with_x(0.0).with_z(0.0) + shift, wide, Look::Floor);
                slide(l, group, block, top.with_y(0.0), true);
            }
        }
    }

    // 1 나무 한 바퀴: 줄기의 서쪽, 북쪽, 동쪽 봉오리를 깨우면 첫 뿌리가 나온다.
    for spot in BUD_SPOTS {
        l.switches.push(bell(BUDS, spot + shift, None));
    }
    l.add_enemy(EnemyKind::Chaser, v(15.0, 0.6, -14.0), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, v(-15.0, 0.6, -10.0), Vec3::X);
    // 3 뿌리 사이 갱
    l.wall(v(12.0, 9.0, 3.2), v(20.0, 16.3, 3.8), Look::Prop);
    l.wall(v(13.5, 12.0, 8.8), v(19.5, 19.0, 9.6), Look::Prop);
    l.wall(v(12.0, 9.0, 3.8), v(20.0, 16.3, 4.0), Look::Rough);
    l.wall(v(13.5, 12.0, 8.6), v(19.5, 18.3, 8.8), Look::Rough);
    // 6 흔들리는 가지
    let (sway, wide) = SPOTS[SWAY];
    l.mover(sway + shift + Vec3::Z * 1.5, sway + shift - Vec3::Z * 1.5, wide, 5.0, 0.0);
    // 7 문지기 둘, 8 공에서 2단 점프. 남쪽 턱이 공을 멈춘다.
    l.add_enemy(EnemyKind::Spiky, v(-11.5, 28.6, -10.5), Vec3::X);
    l.add_nest(EnemyKind::Chaser, v(-15.0, 28.6, 5.5), Vec3::Z);
    l.wall(v(-20.0, 28.0, 7.2), v(-12.0, 28.4, 7.5), Look::Hedge);
    // 9 나무 뒤 풍경: 가지의 서쪽 끝에서만 보인다. 밑의 잎이 아래에서 오는 방울을 막는다.
    l.switches.push(bell(CHIME, CHIME_SPOT + shift, None));
    l.slab(v(-3.5, 35.6, -8.5), Vec2::new(6.0, 7.0), Look::Prop);
    // 11, 12 발판과 가지
    plate(l, PAD, SPOTS[SOUTH[0]].0 + shift, None);
    l.switches.push(bell(CALL, v(-13.0, 41.0, -13.5), None));
    plate(l, PAD_HIGH, SPOTS[SOUTH[1]].0 + shift, None);
    // 13 보아 둔 선반과 덩굴 승강기
    l.slab(SHELF + shift, Vec2::new(6.0, 5.0), Look::Prop);
    l.mover(v(15.5, 30.3, 17.5), v(15.5, 38.7, 17.5), Vec2::splat(3.0), 7.0, 0.0);
    l.floor_mut().finds.push((v(21.0, 30.8, 14.0), BOULDER));
    // 14 숙는 가지: 한 사람이 끝에 서면 양쪽에 디딤돌이 반쪽씩 나온다. 혼자면 내려와도 한참 남아 있다.
    for (group, pad, side) in [(BOW[0], SOUTH[2], -1.6), (BOW[1], NORTH[2], 1.6)] {
        plate(l, group, SPOTS[pad].0 + shift, None);
        for (n, wide, aside) in [(SOUTH[3], Vec2::new(4.0, 2.9), Vec3::Z), (NORTH[3], Vec2::new(2.9, 3.4), Vec3::X)] {
            let top = SPOTS[n].0;
            let block = l.slab(top * Vec3::Y + aside * side + shift, wide, Look::Gate(group));
            slide(l, group, block, top.with_y(0.0), false);
        }
    }
    // 15 꼭대기에서 만나기
    l.switches.push(bell(TREE, v(-3.5, 51.8, 1.0), None));

    for top in [7.0, 14.5, 20.0, 25.5, 31.5, 40.5, 46.0] {
        l.net([at, at + WIDE], DEEP, top);
    }
    // 선반으로 뛰어내리는 곳만 비운다.
    l.net([at, at + AXIS + 13.0], DEEP, 36.5);
    l.net([at + AXIS + 13.0, at + WIDE], [DEEP[0], 10.0], 36.5);

    let floor = l.floor_mut();
    // 마른 그루터기: 변신을 배운 뒤 다시 오면 날아올라 구멍에 든다.
    floor.winds.push(Wind { pos: v(-16.5, 0.0, 12.0), radius: 2.2, height: 26.0, group: None, on: true });
    let hollow = v(-21.5, 24.0, 17.0);
    floor.coins.extend([(-10.0, 1.5, 0.0), (0.0, 1.5, -11.0), (10.0, 1.5, 0.0), (0.0, 6.2, 15.0), (10.0, 10.0, 11.0), (-1.5, 24.0, -17.0), (1.5, 24.0, -17.0), (-15.0, 36.0, 11.0), (17.0, 44.0, 2.0), (0.0, 44.0, -17.0), (15.8, 37.0, 14.5), (17.6, 34.0, 14.2), (19.0, 31.3, 14.0)].map(|(x, y, z)| v(x, y, z)));
    floor.coins.extend([-1.6, -0.8, 0.0, 0.8, 1.6].map(|x| hollow + Vec3::new(x, 1.0, 0.0)));
    floor.camps.extend([(3.0, 0.0, 21.0), (13.5, 17.0, 1.0), (-18.5, 28.0, -0.5), (-11.5, 35.0, 14.0), (10.5, 39.0, 11.0), (3.0, 50.0, 3.0)].map(|(x, y, z)| v(x, y, z)));
    for (spot, big) in [(v(-20.0, 0.8, 18.0), false), (v(18.0, 17.8, -2.5), false), (v(-9.0, 28.8, -13.0), false), (v(-10.0, 35.8, 11.0), true), (v(-3.0, 50.8, -4.0), false), (hollow + Vec3::new(-1.0, 0.8, 1.5), true)] {
        l.add_fruit(spot, big);
    }
    l.slab(hollow, Vec2::splat(5.0), Look::Prop);
    post(l, Lesson::DoubleJump, v(0.0, 8.5, 5.8), Vec3::X);
    post(l, Lesson::Stand, v(-5.8, 32.0, 3.0), Vec3::Z);

    // 갱은 바깥에서 옆으로 보고, 꼭대기는 멀리서 내려다본다. 나머지는 둘레를 여덟 쪽으로 나눠 늘 줄기를 본다.
    l.zone(v(13.0, 10.0, 3.8), v(20.0, 18.6, 8.8), View::Side { dir: Vec3::NEG_X, at: v(16.5, 0.0, 0.0) });
    l.zone(v(-6.5, 49.5, -6.5), v(6.5, 60.0, 6.5), View::Fixed { eye: v(0.0, 62.0, 27.0), target: v(0.0, 50.0, 0.0) });
    for x in [-1.0, 1.0, 0.0] {
        for z in [-1.0, 1.0, 0.0] {
            let side = Vec3::new(x, 0.0, z);
            // 0이면 가운데 띠, 아니면 그 바깥이다.
            let span = |way: f32| if way == 0.0 { [-7.0, 7.0] } else if way < 0.0 { [-25.0, -7.0] } else { [7.0, 25.0] };
            let ([west, east], [north, south]) = (span(x), span(z));
            if side != Vec3::ZERO {
                l.zone(v(west, -20.0, north), v(east, 60.0, south), View::Follow(-side.normalize()));
            }
        }
    }
}

/// 두 사람의 버튼을 나란히 보여 준다. `across`는 읽는 쪽의 오른쪽이다.
pub(super) fn post(l: &mut Level, lesson: Lesson, at: Vec3, across: Vec3) {
    for (player, side) in [(0, -2.7), (1, 2.7)] {
        l.signs.push(Sign { lesson, player, pos: at + across * side, across });
    }
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |group| w.level.group_on(group, w.tick);
    if !on(BUDS) {
        "줄기를 한 바퀴 돌며 종 셋을 치자"
    } else if !on(CHIME) {
        "가지를 타고 올라 나무 뒤의 종을 찾자"
    } else if !on(CALL) {
        "두 계단이 서로의 가지를 내민다"
    } else {
        "꼭대기의 종을 치자"
    }
}

/// 다음에 디딜 가지. 갈라진 뒤에는 `goal`이 있는 계단으로, 아니면 갈림길로 돌아간다.
fn next(here: usize, goal: usize) -> usize {
    let way = |side: [usize; 4]| (0..=FORTH).chain(side).chain([TOP]).collect::<Vec<_>>();
    for way in [way(SOUTH), way(NORTH)] {
        let find = |n: usize| way.iter().position(|&m| m == n);
        if let (Some(from), Some(to)) = (find(here), find(goal)) {
            return way[if to > from { from + 1 } else { from.saturating_sub(1).max(to) }];
        }
    }
    let side = if SOUTH.contains(&here) { SOUTH } else { NORTH };
    side.iter().position(|&n| n == here).filter(|&n| n > 0).map_or(FORTH, |n| side[n - 1])
}

/// 방 안에 있고 아직 끝내지 않았을 때의 자동 입력. 끝낸 뒤 나가는 것은 `garden::bot`이 한다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let (w, p) = (bot.w, bot.p);
    let shift = Vec3::X * (at + AXIS);
    let q = p.pos - shift;
    let feet = q.y - RADIUS;
    let spot = |of: Vec3| {
        let on = |&(_, &(top, wide)): &(usize, &(Vec3, Vec2))| (top.y - of.y).abs() < 1.8 && (of.x - top.x).abs() < wide.x / 2.0 + 0.6 && (of.z - top.z).abs() < wide.y / 2.0 + if top == SPOTS[SWAY].0 { 2.1 } else { 0.6 };
        SPOTS.iter().enumerate().find(on).map(|s| s.0)
    };
    // 떠 있을 때는 마지막으로 디딘 가지에서 이어 간다. 흔들리는 가지는 안전한 자리로 남지 않는다.
    let swayed = p.ground.is_none() && (p.stood - SPOTS[SWAY].0.y).abs() < 0.1;
    let here = match p.ground {
        Some(_) => spot(q - Vec3::Y * RADIUS),
        None if swayed => Some(SWAY),
        None => spot(p.safe - shift - Vec3::Y * RADIUS),
    };
    let here = here.unwrap_or(if feet < 5.0 { GROUND } else { FORTH });
    let shoot = |stand: Vec3, bell: Vec3| {
        let way = (bell - q).with_y(0.0).normalize();
        if (stand - q).with_y(0.0).length() > 0.7 {
            return bot.walk(stand + shift);
        }
        let turned = p.facing.dot(way) > 0.95;
        Input { attack: turned, ..bot.walk(p.pos + way * if turned { 0.0 } else { 0.4 }) }
    };
    let foe = |input: Input| Input { attack: input.attack || sees_enemy(w, bot.i) && w.level.enemies.iter().any(|e| e.alive && e.pos.distance(p.pos) < 9.0 && (e.pos.y - p.pos.y).abs() < 1.5), ..input };

    if here == GROUND {
        let left = |n: &usize| w.level.switches.iter().any(|s| s.pos == BUD_SPOTS[*n] + shift && s.on_until == 0);
        // 둘이면 반대쪽부터 돈다.
        let bud = if bot.i == 1 && !w.solo() { (0..3).rev().find(left) } else { (0..3).find(left) };
        let goal = bud.map_or(Vec3::new(bot.lane, 0.0, 20.8), |n| (BUD_SPOTS[n] * 1.9).with_y(0.0));
        let turn = |a: Vec3| a.x.atan2(a.z);
        let gap = (turn(goal) - turn(q) + 3.0 * std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        if gap.abs() > 0.5 {
            // 줄기를 돌아간다.
            let ahead = turn(q) + 0.5 * gap.signum();
            return foe(bot.walk(Vec3::new(ahead.sin(), 0.0, ahead.cos()) * 13.0 + shift));
        }
        return match bud {
            Some(n) => foe(shoot(goal, BUD_SPOTS[n])),
            None => spring(bot, SPOTS[ROOT].0 + shift, SPOTS[ROOT].1),
        };
    }
    let on = |group| bot.on(group);
    let duo = !w.solo();
    // 종과 북쪽 계단은 2P가, 발판은 1P가 맡는다. 혼자면 두 계단을 오간다.
    let goal = if !on(CHIME) {
        FORTH
    } else if !w.level.gates.iter().any(|g| g.group == PAD && g.t > 0.0) {
        if duo && bot.i == 1 { NORTH[0] } else { SOUTH[0] }
    } else if !on(CALL) {
        if duo && bot.i == 0 { SOUTH[0] } else { NORTH[1] }
    } else if !w.level.gates.iter().any(|g| g.group == PAD_HIGH && g.t > 0.0) {
        if duo && bot.i == 1 { NORTH[1] } else { SOUTH[1] }
    } else if NORTH.contains(&here) && (bot.i == 1 || here == NORTH[2]) {
        NORTH[2]
    } else {
        SOUTH[2]
    };
    let ready = |n: usize| w.level.gates.iter().any(|g| g.group == n && g.t >= 1.0);
    if feet > 49.0 {
        return shoot(Vec3::new(-0.5, 50.0, 1.0), Vec3::new(-3.5, 0.0, 1.0));
    }
    if (p.stood - SPOTS[SOUTH[3]].0.y).abs() < 0.3 {
        return spring(bot, SPOTS[TOP].0 + shift, SPOTS[TOP].1);
    }
    // 디딤돌은 나온 반쪽만 밟는다.
    let half = BOW.iter().position(|&g| ready(g)).map(|n| [-1.6, 1.6][n]);
    let climbs = !duo || bot.i == 1;
    if let Some(aside) = half.filter(|_| climbs && here == goal) {
        let (step, wide) = SPOTS[if goal == SOUTH[2] { SOUTH[3] } else { NORTH[3] }];
        let step = if goal == SOUTH[2] { step + Vec3::Z * aside } else { step + Vec3::X * aside };
        return spring(bot, step + shift, wide.min(Vec2::splat(2.9)));
    }
    if here == goal {
        return match goal {
            FORTH => shoot(Vec3::new(-16.2, 35.0, 10.4), CHIME_SPOT),
            n if n == NORTH[1] && !on(CALL) => shoot(Vec3::new(-13.0, 39.0, -9.5), Vec3::new(-13.0, 41.0, -13.5)),
            // 둘이면 2P는 1P가 선 발판에 겹치지 않게 비켜 선다.
            n => bot.walk(SPOTS[n].0 + shift + Vec3::Z * if duo && bot.i == 1 { -1.8 } else { 0.0 }),
        };
    }
    let to = next(here, goal);
    let (top, wide) = SPOTS[to];
    let open = |group| ready(group);
    let hidden = [(SOUTH[0], CHIME), (NORTH[0], CHIME), (NORTH[1], PAD), (SOUTH[1], CALL), (NORTH[2], PAD_HIGH)];
    if hidden.iter().any(|&(n, group)| n == to && !open(group)) {
        return bot.walk(SPOTS[here].0 + shift);
    }
    match (here, to) {
        (SHAFT, EAST) => shaft(bot, q),
        (REST, FORTH) => perch(bot, shift),
        // 가지가 이쪽으로 와 있을 때 건넌다.
        _ => foe(spring(bot, top + shift, wide)),
    }
}

/// 뿌리 사이를 남북으로 차며 오른다.
fn shaft(bot: &Bot, q: Vec3) -> Input {
    let p = bot.p;
    let feet = q.y - RADIUS;
    let middle = Vec3::new(bot.p.pos.x - q.x + 16.5, 0.0, 6.3);
    if feet > 16.4 || q.z < 3.8 {
        return Input { jump: p.vel.y > 0.0, ..bot.walk(middle.with_z(0.0)) };
    }
    if p.ground.is_some() && (middle - p.pos).with_y(0.0).length() > 1.0 {
        return bot.walk(middle);
    }
    let way = if p.vel.z.abs() > 0.5 { p.vel.z.signum() } else { p.wall.map_or(-1.0, |(n, _)| n.z) };
    let jump = if p.wall.is_some() || p.ground.is_some() { !p.held.jump } else { p.vel.y > 0.0 };
    let camera = bot.w.cameras[bot.i];
    Input { stick: Vec2::new(camera.right().z, camera.heading.z) * way, jump, ..Default::default() }
}

/// 잠든 적을 남쪽 턱까지 밀고 밟아 두 번 뛴다.
fn perch(bot: &Bot, shift: Vec3) -> Input {
    let p = bot.p;
    let (top, wide) = SPOTS[FORTH];
    if bot.on_ball(p) || p.ground.is_none() && p.stood > 29.0 {
        return spring(bot, (top + shift).with_x(p.pos.x.clamp(shift.x - 16.0, shift.x - 10.0)), wide);
    }
    let span = [shift.x - 20.5, shift.x - 11.0];
    let wait = Vec3::new(-14.0, 28.0, -0.5) + shift;
    if !bot.lead(span) {
        return bot.walk(wait);
    }
    match bot.ball(span) {
        None => bot.wrap(wait + Vec3::X * -2.0, span),
        Some(ball) if ball.z < 5.9 => bot.push(ball, Vec3::Z),
        Some(ball) => bot.mount(ball),
    }
}

/// 윗면이 `goal`이고 폭이 `wide`인 자리로 뛰어 건넌다. 한 번으로 모자라면 꼭대기에서 한 번 더 뛴다.
pub(super) fn spring(bot: &Bot, goal: Vec3, wide: Vec2) -> Input {
    let p = bot.p;
    let feet = p.pos.y - RADIUS;
    let to = (goal - p.pos).with_y(0.0);
    // 자리의 가장자리까지
    let gap = (Vec2::new(to.x, to.z).abs() - wide / 2.0).max(Vec2::ZERO).length();
    let dir = to.normalize_or_zero();
    if p.ground.is_some() && gap < 0.6 && goal.y > feet + 1.0 {
        // 바로 밑에서 뛰면 머리를 부딪친다.
        return bot.walk(p.pos - to.normalize_or(Vec3::Z) * 3.0);
    }
    let jump = if p.ground.is_some() {
        let edge = bot.w.level.ground_below(p.pos + dir * (0.5 + p.speed() * 0.03)).is_none_or(|g| g.dist > RADIUS + 1.0);
        !p.held.jump && gap > 0.0 && (edge && goal.y > feet - 6.0 || goal.y > feet + 0.4 && gap < 3.0)
    } else if p.vel.y > 1.5 {
        true
    } else {
        let high = feet - goal.y;
        let fall = p.vel.y * p.vel.y + 60.0 * high;
        let time = if fall > 0.0 { (p.vel.y + fall.sqrt()) / 30.0 } else { 0.0 };
        p.air_jump && !p.held.jump && (high < 0.3 || p.speed() * time < gap + 0.6)
    };
    // 아직 자리의 밑면보다 낮으면 그 밑으로 들어가지 않는다.
    let low = p.ground.is_none() && feet + 1.2 < goal.y && gap < 2.5;
    Input { jump, ..bot.walk(if low { p.pos + dir * (gap - 0.7) } else { goal }) }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::State;
    use crate::castle::Place;

    /// 방 하나만 있는 층.
    pub(crate) fn alone(wide: f32, last: usize, build: fn(&mut Level, f32)) -> Level {
        let mut l = Level::rooms(Place::Garden, &[[0.0, wide]], wide);
        build(&mut l, 0.0);
        l.floor_mut().last = Some(last);
        l
    }

    /// 끝날 때까지 돌리고 틱을 돌려준다. `flip`의 틱에는 그 사람이 들어오거나 나간다.
    pub(crate) fn finish(w: &mut World, bot: fn(&Bot, f32) -> Input, last: usize, flip: Option<(u32, usize)>, seconds: u32) -> u32 {
        let mut walked = 0.0;
        // 0틱에는 모든 스위치가 켜진 것으로 보인다.
        w.step([Input::default(); 2]);
        let start = w.tick;
        while !w.level.group_on(last, w.tick) {
            assert!(w.tick - start < seconds * 60, "{seconds}초 안에 못 끝냈다: {flip:?} {:?}", w.players.iter().flatten().map(|p| (p.pos, p.vel)).collect::<Vec<_>>());
            if let Some((_, i)) = flip.filter(|f| f.0 == w.tick) {
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
            }
            let inputs = std::array::from_fn(|i| match &w.players[i] {
                Some(p) if p.state == State::Active => bot(&Bot::new(w, i, p), 0.0),
                _ => Input::default(),
            });
            w.step(inputs);
            if std::env::var("T").is_ok_and(|t| { let v: Vec<u32> = t.split(',').map(|x| x.parse().unwrap()).collect(); (v[0]..v[1]).contains(&w.tick) && w.tick % v[2] == 0 }) { for (i, p) in w.players.iter().enumerate() { if let Some(p) = p { println!("{} {i} {:.1} v{:.1} g{} {:?} j{} a{}", w.tick, p.pos, p.vel, p.ground.is_some(), p.state, inputs[i].jump, inputs[i].attack); } } }
            walked += w.players.iter().flatten().next().map_or(0.0, |p| p.pos.distance(p.prev_pos).min(1.0));
        }
        let ticks = w.tick - start;
        println!("{:.0}초, {walked:.0}m, 떨어짐 {}, 기절 {}", ticks as f32 / 60.0, w.falls, w.faints);
        ticks
    }

    fn from_camp(players: &[usize], camp: Option<usize>) -> World {
        let mut w = World::new(alone(WIDE, TREE, build));
        w.party.clear(Place::Rooms);
        w.level.floor_mut().camp = camp;
        let done = [0, 1, 1, 1, 4, 5][camp.unwrap_or(0)];
        let on = &[BUDS, CHIME, PAD, CALL, PAD_HIGH][..done];
        w.level.switches.iter_mut().filter(|s| on.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        players.iter().for_each(|&i| w.join(i));
        w
    }

    #[test]
    fn everyone_climbs_the_tree_from_every_camp() {
        for players in [&[0][..], &[1], &[0, 1]] {
            for camp in 0..6 {
                print!("{players:?} {camp}: ");
                finish(&mut from_camp(players, Some(camp)), bot, TREE, None, 180);
            }
        }
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_tree() {
        for tick in (200..6000).step_by(400) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                print!("{players:?} {tick}: ");
                finish(&mut from_camp(players, Some(0)), bot, TREE, Some((tick, i)), 240);
            }
        }
    }
}
