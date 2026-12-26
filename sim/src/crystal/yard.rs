//! 앞마당. 해자에 비친 빛을 얼려 건너는 법을 배우고, 새싹을 타고 담을 넘고, 두 거울로 달빛을 이어 폭포로 가는 문 위의 눈을 깨운다.
//!
//! 북쪽은 건물에 붙은 길이고, 남쪽은 층층이 꺼진 둥근 연못 셋이다. 장미 다리에서 돌아오면 테라스의 종이 동쪽을 연다.

use glam::{Quat, Vec2, Vec3};

use super::falls::swing;
use super::floor::{CROWN, SPANS, WIND, YARD, base, chase, coins, fan, ragged, reach, shoot};
use super::light::{self, Lamp};
use super::works;
use crate::camera::{Shot, View};
use crate::castle::{HEDGE, Wind};
use crate::level::{Block, EnemyKind, Hook, Lesson, Level, Look, Sign, SwitchKind};
use crate::rooms::{Bot, bell, sign_to, slide};
use crate::rpg::Ware;
use crate::{Input, World};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// 폭포로 가는 문의 눈과 그 문의 번호.
pub const EYE: usize = 69;
/// 북쪽 길과, 연못까지의 남쪽 끝.
pub const SIDES: [f32; 2] = [-8.0, 18.0];
const PATH: f32 = 8.0;
/// 연못의 가운데 x. 둥근 단은 모두 남쪽 끝의 한 점을 가운데로 한다.
pub const PONDS: [f32; 3] = [10.0, 46.0, 86.0];
/// 연못 바닥의 높이와, 단마다의 바깥 반지름.
pub const DEEP: f32 = -3.2;
/// 첫 뜰을 가르는 해자의 두 물가와, 그 위에 빛을 뻗는 붙박이 거울과 등. 뒤의 연못과 이어진다.
pub const MOAT: [f32; 2] = [8.6, 15.0];
const GUIDE: [Vec3; 2] = [Vec3::new(6.2, 0.0, -2.6), Vec3::new(2.4, 3.9, -4.4)];
const RINGS: [f32; 5] = [4.4, 6.4, 8.2, 9.8, 13.5];
const AXIS: f32 = 19.0;
/// 두 거울의 밑동과 등의 유리와, 폭포로 가는 문과 그 위의 눈.
pub const MIRRORS: [Vec3; 2] = [Vec3::new(49.0, 0.0, 5.6), Vec3::new(62.5, 0.0, 4.2)];
pub const LANTERN: Vec3 = Vec3::new(38.0, 3.9, 9.6);
pub const DOOR: Vec3 = Vec3::new(60.0, 0.0, -6.6);
pub const PUPIL: Vec3 = Vec3::new(60.0, 6.4, -7.0);

pub(crate) fn build(l: &mut Level) {
    let [north, south] = SIDES;
    l.casting(YARD);
    l.fence(SPANS[YARD], SIDES, [14.0, 14.0, 14.0, HEDGE]);
    base(l, YARD, SIDES, DEEP);
    let stage = |l: &mut Level, from: Vec3, to: Vec3| _ = l.wall(from, to, Look::Stage);
    // 북쪽 길과, 연못 사이의 뭍
    for [west, east] in [[0.0, MOAT[0]], [MOAT[1], 20.0], [24.5, 67.6], [67.6, 108.0]] {
        stage(l, v(west, DEEP, north), v(east, 0.0, PATH));
    }
    for [west, east] in [[0.0, 2.0], [18.0, 20.0], [24.5, 38.0], [54.0, 78.0], [94.0, 108.0]] {
        stage(l, v(west, DEEP, PATH), v(east, 0.0, south));
    }
    // 해자. 떨어져도 얕고, 북쪽의 무너진 돌을 밟고 어느 쪽으로든 나온다.
    for (x, way) in [(MOAT[0], 1.0), (MOAT[1], -1.0)] {
        ragged(l, x, way, [north, PATH], 0.0, [DEEP, 0.0]);
        let step = x + way * 1.3;
        stage(l, v(x.min(step) - 0.4, DEEP, north), v(x.max(step) + 0.4, -1.5, -5.6));
    }
    for x in PONDS {
        for (n, ring) in RINGS.windows(2).enumerate() {
            // 맨 위의 단은 옆의 뭍에 닿는 데서 그친다.
            let arc = if n == 3 { [35.0, 145.0] } else { [0.0, 180.0] };
            let build = |l: &mut Level, arc: [f32; 2], count: u32| fan(l, v(x, DEEP + 0.8 * (n as f32 + 1.0), AXIS), [ring[0], ring[1]], arc, count, 0.8 * (n as f32 + 1.0));
            // 첫 연못의 맨 위 단은 해자에서 끊긴다.
            if n == 3 && x == PONDS[0] {
                build(l, [35.0, 62.0], 2);
                build(l, [100.0, 145.0], 3);
            } else {
                build(l, arc, 8);
            }
        }
    }
    // 담
    stage(l, v(20.0, DEEP, north), v(24.5, 7.2, south));
    // 숨은 발판으로 오르는 동전 선반
    stage(l, v(1.0, 6.2, north), v(5.5, 6.9, -5.2));
    l.slab(v(7.7, 1.4, -6.2), Vec2::splat(2.2), Look::Ghost);
    coins(l, v(1.7, 7.7, -6.6), Vec3::X * 1.1, 4);
    coins(l, v(21.0, 8.0, 0.0), Vec3::X * 1.3, 3);
    // 금빛 문의 단서: 벽 앞에서 끝나는 동전 줄
    l.hidden_shop(v(33.0, 0.0, -6.8), &[(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Basket, 15), (Ware::Cake, 30)]);
    coins(l, v(33.0, 0.8, 1.5), Vec3::NEG_Z * 1.8, 4);
    l.add_enemy(EnemyKind::Chaser, v(29.0, 0.6, 3.0), Vec3::Z);

    // 보물: 유리 상자 안의 발판에는 던진 상자만 닿고, 그 바람을 새가 탄다. 나중에는 고리로도 오른다.
    let case = v(43.0, 0.0, -6.0);
    for (from, to) in [
        (v(-1.9, 0.0, 1.7), v(1.9, 7.5, 1.9)),
        (v(-1.9, 0.0, -2.0), v(-1.7, 7.5, 1.7)),
        (v(1.7, 0.0, -2.0), v(1.9, 7.5, 1.7)),
        // 날던 2P가 빠지면 나올 수 없으므로 뚜껑을 덮는다.
        (v(-1.9, 7.3, -2.0), v(1.9, 7.5, 1.9)),
    ] {
        l.wall(case + from, case + to, Look::Barrier);
    }
    l.switch(SwitchKind::Plate, WIND, case);
    l.add_crate(WIND, v(38.5, 0.6, 4.5));
    l.floor_mut().winds.push(Wind { pos: v(43.5, 0.0, 1.5), radius: 2.0, height: 14.0, group: Some(WIND), on: false, anyone: false });
    stage(l, v(47.0, 9.3, north), v(54.5, 10.0, -4.5));
    l.hooks.push(Hook { pos: v(50.5, 14.0, -3.0), group: None });
    coins(l, v(48.5, 10.8, -6.0), Vec3::X * 1.5, 4);
    l.add_fruit(v(53.8, 10.8, -7.0), true);

    // 처음 보는 빛은 이미 해자 위로 뻗어 있다. 얼리면 동전이 놓인 길이 된다.
    let [guide, lantern] = GUIDE;
    l.floor_mut().crystal.lamps.push(Lamp::new(lantern, guide, [90.0; 2], 90.0));
    stage(l, guide - v(0.55, 0.0, 0.55), guide + v(0.55, 2.2, 0.55));
    stage(l, lantern - v(0.5, 3.9, 0.5), lantern + v(0.5, 0.6, 0.5));
    coins(l, v(9.9, 0.8, guide.z), Vec3::X * 1.9, 3);
    l.signs.extend([0, 1].map(|player| Sign { lesson: Lesson::Freeze, player, pos: v(11.8, 4.4, -7.4), across: Vec3::X }));
    // 달빛: 등 → 첫 거울 → 둘째 거울 → 문 위의 눈
    let [near, far] = MIRRORS;
    let mut first = Lamp::new(LANTERN, near, [20.0, 170.0], 40.0);
    first.rests = vec![far + Vec3::Y * light::SKIM];
    first.road = false;
    let feed = l.floor_mut().crystal.lamps.len();
    let mut second = Lamp::relay(far, [-240.0, -30.0], -60.0, feed, &[(EYE, PUPIL)]);
    second.keeps = light::DWELL;
    l.floor_mut().crystal.lamps.extend([first, second]);
    l.switch(SwitchKind::Landing, EYE, PUPIL);
    for foot in MIRRORS {
        stage(l, foot - v(0.55, 0.0, 0.55), foot + v(0.55, 2.2, 0.55));
    }
    stage(l, LANTERN - v(0.5, 3.9, 0.5), LANTERN + v(0.5, 0.6, 0.5));
    l.signs.extend([0, 1].map(|player| Sign { lesson: Lesson::Grip, player, pos: v(53.2, 4.2, -6.4), across: Vec3::X }));

    // 무너진 회랑. 부러진 기둥 밑동이 줄지어 서고, 쓰러진 기둥과 담의 조각이 남쪽을 에워싼다. 거울과 문으로 가는 길은 비운다.
    for (x, z, tall) in [(26.6, 11.2, 3.4), (30.8, 11.2, 1.3), (35.0, 11.2, 2.3), (56.2, 12.4, 0.9), (60.4, 12.4, 1.5), (64.6, 12.4, 2.6), (71.4, 9.6, 3.0), (101.0, 11.6, 1.2), (105.4, 11.6, 3.6)] {
        stage(l, v(x - 1.15, 0.0, z - 1.15), v(x + 1.15, 0.35, z + 1.15));
        stage(l, v(x - 0.8, 0.35, z - 0.8), v(x + 0.8, 0.35 + tall, z + 0.8));
    }
    for (x, z, turn) in [(31.4, 14.6, 0.35f32), (59.6, 15.6, -0.28), (103.4, 14.9, 0.5)] {
        for (n, tall) in [1.5, 1.35, 1.45].into_iter().enumerate() {
            let rot = Quat::from_rotation_y(turn + (n as f32 - 1.0) * 0.12);
            l.blocks.push(Block { center: v(x, tall / 2.0, z) + rot * Vec3::X * (n as f32 - 1.0) * 2.5, half: Vec3::new(1.1, tall / 2.0, 0.75), rot, look: Look::Stage });
        }
    }
    for (x, wide, tall) in [(25.7, 1.2, 4.6), (28.1, 1.2, 2.8), (35.6, 1.3, 1.6), (55.3, 1.2, 1.9), (66.0, 1.4, 3.1), (107.0, 1.0, 4.2)] {
        stage(l, v(x - wide, 0.0, 16.7), v(x + wide, tall, south));
    }

    // 동쪽은 테라스에서 종을 울려야 이어진다.
    stage(l, v(67.6, 0.0, north), v(68.4, 14.0, -2.0));
    stage(l, v(67.6, 4.0, -2.0), v(68.4, 14.0, 2.0));
    stage(l, v(67.6, 0.0, 2.0), v(68.4, 6.4, 9.0));
    stage(l, v(67.6, 0.0, 9.0), v(68.4, 3.4, south));
    l.wall(v(67.6, 6.4, 2.0), v(68.4, 14.0, 9.0), Look::Unseen);
    l.wall(v(67.6, 3.4, 9.0), v(68.4, 14.0, south), Look::Unseen);
    l.wall(v(67.6, 14.0, north), v(68.4, 60.0, south), Look::Unseen);
    let block = l.wall(v(67.6, 0.0, -2.0), v(68.4, 4.0, 2.0), Look::Gate(CROWN));
    slide(l, CROWN, block, Vec3::NEG_Y * 4.2, true);
    stage(l, v(80.0, 11.0, north), v(100.0, 12.0, -2.0));
    // 테라스의 끝이 부서져 들쭉날쭉하다.
    for (x, z) in [(83.0, -1.2), (90.5, -0.7), (96.0, -1.4)] {
        stage(l, v(x - 1.6, 11.2, -2.0), v(x + 1.6, 12.0, z));
    }
    l.switches.push(bell(CROWN, v(76.5, 13.6, -5.0), None));
    coins(l, v(78.0, 9.0, -4.0), v(-1.0, -2.4, 0.6), 4);
    l.add_enemy(EnemyKind::Spiky, v(88.0, 0.6, 2.0), Vec3::Z);

    // 연못 바닥의 동전
    for x in PONDS {
        coins(l, v(x - 1.4, DEEP + 1.5, 15.4), Vec3::X * 1.4, 3);
    }
    for (x, y, z, big) in [(16.6, 0.8, 5.0, false), (49.0, DEEP + 0.8, 17.4, true), (74.0, 0.8, 5.0, false), (100.0, 0.8, 5.5, true)] {
        l.add_fruit(v(x, y, z), big);
    }
    sign_to(l, Lesson::Shoot, v(19.6, 5.4, 0.0), Vec3::X);
    l.floor_mut().camps.extend([v(5.0, 0.0, 3.0), v(55.0, 0.0, -3.0), v(97.0, 12.0, -4.5), v(101.0, 0.0, 2.0)]);
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);

    let zone = |l: &mut Level, x: [f32; 2], y: [f32; 2], z: [f32; 2], view: View| l.zone(v(x[0], y[0], z[0]), v(x[1], y[1], z[1]), view);
    // 동전 선반은 옆에서 보아야 숨은 발판과의 사이가 보인다.
    zone(l, [-1.0, 9.5], [-20.0, 60.0], [north, -4.9], View::follow(Vec3::NEG_Z));
    // 첫 뜰은 남서쪽 뒤에서 빛과 해자를 함께 내려다보고, 그대로 두 사람을 따라 새싹을 타고 담 위로 오른다.
    l.both(v(-1.0, -20.0, north), v(25.5, 60.0, south), chase(Vec3::new(0.88, 0.0, -0.475), Shot { back: 10.0, up: 5.6, ahead: 4.5, aim: 0.6, lens: 64.0, solid: true }));
    // 등과 두 거울과 문과 눈을 한 화면에 담는다. 두 사람이 함께 본다.
    l.both(v(45.5, -20.0, north), v(67.8, 8.5, south), View::fixed(v(47.5, 13.0, 24.5), v(54.0, 2.7, 0.0)));
    // 테라스에서는 종을 보고 서쪽으로 간다. 종 밑에 내려선 다음에야 북쪽의 문을 본다.
    zone(l, [68.0, 80.0], [-20.0, 60.0], [north, PATH], View::behind(Vec3::NEG_X));
    zone(l, [80.0, 109.0], [10.0, 60.0], [north, PATH], View::behind(Vec3::NEG_X));
    zone(l, [53.0, 109.0], [-20.0, 60.0], SIDES, View::follow(Vec3::NEG_Z));
    zone(l, [-1.0, 53.0], [-20.0, 60.0], SIDES, View::behind(Vec3::X));
}

/// 들어서면 어두운 구석에서 빛을 따라 낮게 나아가 해자 위의 길을 본다.
pub(crate) fn step(w: &mut World) {
    let first = w.room() == Some(YARD) && !w.level.group_on(EYE, w.tick) && moated(w);
    works::once(w, 2, first, View::glide([v(-0.6, 3.4, 0.6), v(1.2, 2.6, -0.6)], [v(9.0, 0.6, 0.0), v(15.0, 0.4, -1.6)]), 90);
}

/// 해자 앞에 선 사람이 있는지.
pub(crate) fn moated(w: &World) -> bool {
    w.players.iter().flatten().any(|p| p.active() && p.pos.x < MOAT[1]) && !w.players.iter().flatten().any(|p| p.pos.x > MOAT[1])
}

/// 2P가 해자 위의 빛을 얼려 함께 건넌다. 혼자면 스스로 얼린다.
pub(crate) fn road(b: &Bot) -> Input {
    let (lamp, p) = (&light::of(b.w, YARD).1[0], b.p);
    let shore = v(MOAT[0] - 0.7, 0.0, lamp.foot.z + 1.5);
    if b.feet().y < -1.0 {
        // 물에 빠졌으면 무너진 돌을 밟고 나간다.
        let step = v(MOAT[1] - 0.6, 0.0, -6.8);
        return if b.feet().y < -2.0 { b.go(step.x, -1.5, step.z) } else { b.go(17.5, 0.0, -6.0) };
    }
    if lamp.ice.is_some() || p.pos.x > MOAT[0] + 1.0 {
        return if p.pos.x < shore.x - 0.5 { b.walk(shore) } else { b.walk(v(p.pos.x + 3.0, 0.0, lamp.foot.z)) };
    }
    // 짝이 먼저 건넜으면 뛰어넘는다.
    if b.w.players[1 - b.i].as_ref().is_some_and(|q| q.pos.x > MOAT[1]) {
        return reach(b, v(17.5, 0.0, lamp.foot.z));
    }
    if (p.pos - shore).with_y(0.0).length() > 1.0 {
        return b.walk(shore - Vec3::X * if b.i == 0 && !b.w.solo() { 0.8 } else { 0.0 });
    }
    if b.w.solo() || b.i == 1 { super::falls::breathe(b, lamp) } else { Input::default() }
}

/// 한 사람은 첫 거울을, 한 사람은 둘째 거울을 돌린다. 혼자면 차례로 돌린다.
pub(crate) fn bot(b: &Bot) -> Input {
    let [_, first, second] = light::of(b.w, YARD).1 else { unreachable!("앞마당의 거울은 셋이다") };
    let aimed = first.faces(second.glass());
    let mine = if b.w.solo() { if aimed { second } else { first } } else if b.i == 0 { first } else { second };
    let goal = if std::ptr::eq(mine, first) { second.glass() } else { PUPIL };
    // 받침을 들이받지 않게 북쪽 곁에 선다.
    if (b.p.pos - mine.foot).with_y(0.0).length() > 2.0 {
        return b.go(mine.foot.x, 0.0, mine.foot.z - 1.5);
    }
    if mine.faces(goal) { Input::default() } else { swing(b, mine, goal) }
}

/// 종을 향해 쏠 자리.
pub(crate) fn ring(b: &Bot) -> Input {
    shoot(b, if b.feet().y > 11.0 { v(83.0, 12.0, -5.0) } else { v(83.0, 0.0, 0.0) }, Vec3::NEG_X)
}
