//! 세 팔의 홀. 둥근 네거리에서 뻗은 세 팔이 저마다 다른 기계다. 순서는 자유고, 팔 끝의 등불 셋이 모두 켜져야 나가는 문이 열린다.
//!
//! 서쪽의 속 빈 통은 바닥을 찍은 쪽으로 60도씩 구른다. 통과 함께 도는 격자마다 뚫린 자리가 달라, 그 자리를 밑으로 굴려 와야 한 칸씩 나아간다.
//! 동쪽의 화덕은 기름을 바르고 불씨로 터뜨리면 지느러미가 밀려 90도 돈다. 들어온 아가리를 건너편으로 돌려야 나간다.
//! 북쪽의 국자는 물로 채우는 동안 긴 다리를 벼랑까지 들어 올린다. 덩굴로 매어도 멈춘다.
//! 등불을 켠 팔은 영영 열려 있다.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};

use glam::{Quat, Vec3};

use super::layout::{HALL, LADLE, LAMPS, PIT, SPANS, blade, coins, unseen};
use super::slam::{self, CREAK, LOOSE, SLAM};
use crate::camera::{FOLLOW, Pose, Shot, View, Way};
use crate::level::{Block, EnemyKind, Hook, Level, Look, Switch, SwitchKind};
use crate::rooms::bell;
use crate::rpg::Event;
use crate::spell::Spell;
use crate::turn::Motion;
use crate::works::Deed;
use crate::{RADIUS, World};

/// 네거리의 가운데와 반지름.
pub const HUB: Vec3 = Vec3::new(HALL + 62.0, 0.0, 0.0);
pub const ROUND: f32 = 14.5;
const DEPTH: [f32; 2] = [-68.0, 18.0];

/// 통의 굴대가 지나는 자리와, 굴대에서 여섯 바닥까지.
pub const AXLE: Vec3 = Vec3::new(HALL, 5.6, 0.0);
pub const REACH: f32 = 5.6;
/// 통의 양 끝. 격자는 `GRATES`에 서고, 저마다 `HOLES`번째 바닥 앞이 뚫려 있다.
pub const LONG: [f32; 2] = [16.6, 44.0];
pub const GRATES: [f32; 3] = [34.8, 25.8, 16.8];
pub const HOLES: [i32; 3] = [1, -1, 3];
/// 격자의 구멍과 멎어 있는 벽의 문: 반폭과 높이.
pub const HOLE: [f32; 2] = [1.9, 3.9];
pub const PORCH: [f32; 2] = [2.2, 4.2];

/// 화덕의 가운데와, 둘레를 두른 쇠우리의 안쪽 반지름.
pub const FORGE: Vec3 = Vec3::new(HALL + 98.0, 0.0, 0.0);
pub const CAGE: f32 = 8.0;
pub const MOUTH: f32 = 5.0;
/// 지느러미: 가운데에서 잰 처음과 끝, 높이.
pub const FIN: [f32; 3] = [2.2, 7.6, 3.4];
/// 터진 기름이 지느러미를 미는 거리.
const KICK: f32 = 3.6;
/// 등불을 켜면 밑에서 솟아 화덕을 돌아가는 길: 가운데 반지름, 너비, 솟는 높이.
pub const AROUND: [f32; 3] = [10.9, 3.4, 9.0];

/// 국자의 굴대와 다리의 길이, 쉴 때와 다 들렸을 때의 기울기(라디안).
pub const HINGE: Vec3 = Vec3::new(HALL + 62.0, 0.0, -19.0);
pub const BEAM: f32 = 25.0;
pub const REST: f32 = -0.14;
pub const LIFT: f32 = 0.436;
/// 굴대에서 덩굴을 맬 고리까지.
const TIE: f32 = 13.0;
pub const BOWL: Vec3 = Vec3::new(HALL + 67.4, 0.7, -16.6);
/// 벼랑의 높이.
pub const BROW: f32 = 10.2;

/// 도는 벌의 값 0과 1 사이의 각도. 양쪽으로 두 바퀴까지 적고, 반 바퀴를 넘겨 멎으면 똑같은 자리로 되감는다.
const SPAN: f32 = 2.0 * TAU;
const PULL: f32 = 0.0006;
/// 틱마다 도는 가장 큰 각도. 통과 화덕이 60도와 90도를 한 박자 반에 돈다.
const MOST: f32 = 0.018;

/// 한 축을 함께 도는 벌들. 저마다 제 갈 각도로 가므로 하나가 끼어 늦어도 나머지는 돈다.
#[derive(Clone, Default, Debug)]
pub struct Rotor {
    pub sets: Vec<usize>,
    goal: f32,
    speed: f32,
}

#[derive(Clone, Default, Debug)]
pub struct Arms {
    /// 통과 그 속의 세 격자.
    pub barrel: Rotor,
    pub cage: Rotor,
    pub ladle: usize,
    /// 다리에 달린 고리.
    pub ring: usize,
    basin: usize,
    pub around: usize,
    /// 동쪽 층계참으로 날아 돌아가지 못하게 막은 벽. 등불을 켜면 없앤다.
    veils: Vec<usize>,
    pub lamps: [usize; 3],
}

/// `n`번 벌의 지금 각도.
fn angle(w: &World, n: usize) -> f32 {
    (w.level.floor.as_ref().map_or(0.5, |f| f.sets[n].value) - 0.5) * SPAN
}

/// `a`에서 가장 가까운, `to`와 한 바퀴씩 떨어진 각도.
fn near(a: f32, to: f32) -> f32 {
    to + ((a - to) / TAU).round() * TAU
}

impl Arms {
    pub fn lit(&self, w: &World, n: usize) -> bool {
        w.level.switches[self.lamps[n]].on_until > 0
    }

    /// `n`번 격자의 구멍을 밑으로 가져오려면 더 돌아야 하는 각도. 0이면 지나갈 수 있다.
    pub fn short(&self, w: &World, n: usize) -> f32 {
        let a = angle(w, self.barrel.sets[n + 1]);
        near(a, -(HOLES[n] as f32) * FRAC_PI_3) - a
    }

    /// 화덕의 가운데에서 지느러미 쪽. 아가리는 그 반대쪽이다.
    pub fn fin(&self, w: &World) -> Vec3 {
        Quat::from_rotation_y(angle(w, self.cage.sets[0])) * Vec3::X
    }

    /// 국자에 물이 차 있는지.
    pub fn fed(&self, w: &World) -> bool {
        w.level.switches[self.basin].on_until >= w.tick
    }

    pub fn still(&self) -> bool {
        self.barrel.speed == 0.0 && self.cage.speed == 0.0
    }
}

/// 네거리의 남쪽을 두른 돌난간: 발치의 가운데, 방향, 길이.
pub fn rails() -> [(Vec3, Quat, f32); 6] {
    std::array::from_fn(|n| {
        let turn = Quat::from_rotation_y(-(35.0 + 22.0 * n as f32).to_radians());
        (HUB + turn * Vec3::X * (ROUND - 0.5), turn * Quat::from_rotation_y(FRAC_PI_2), 5.4)
    })
}

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(HALL + x, y, z);
    let [west, east] = SPANS[1];
    let [north, south] = DEPTH;
    for (from, to) in [((west - 1.0, north), (west, south)), ((east, north), (east + 1.0, south)), ((west - 1.0, north - 1.0), (east + 1.0, north)), ((west - 1.0, south), (east + 1.0, south + 1.0))] {
        unseen(l, Vec3::new(from.0, PIT, from.1), Vec3::new(to.0, 70.0, to.1));
    }
    let mut stage = |center: Vec3, half: Vec3, rot: Quat| {
        l.blocks.push(Block { center, half, rot, look: Look::Stage });
        l.blocks.len() - 1
    };
    // 십이각형의 네거리와, 팔마다 첫발을 딛는 자리.
    for n in 0..6 {
        stage(HUB - Vec3::Y * 0.6, Vec3::new(ROUND, 0.6, ROUND * (PI / 12.0).tan()), Quat::from_rotation_y(n as f32 * FRAC_PI_3 / 2.0));
    }
    for (at, turn, long) in rails() {
        stage(at + Vec3::Y * 0.6, Vec3::new(long / 2.0, 0.6, 0.25), turn);
    }
    let mut slab = |low: Vec3, high: Vec3| stage((low + high) / 2.0, (high - low) / 2.0, Quat::IDENTITY);
    slab(v(43.8, -1.2, -3.2), v(49.0, 0.0, 3.2));
    slab(v(3.0, -1.2, -5.0), v(LONG[0] - 0.4, 0.0, 5.0));
    slab(v(75.0, -1.2, -4.0), v(90.4, 0.0, 4.0));
    slab(v(105.4, -1.2, -5.0), v(121.0, 0.0, 5.0));
    slab(v(59.0, -1.2, HINGE.z), v(65.0, 0.0, -13.0));
    // 벼랑. 다리의 끝이 닿는 데는 입술처럼 내밀었다.
    slab(v(57.0, BROW - 5.0, -50.0), v(67.0, BROW, -44.6));
    slab(v(59.0, BROW - 0.7, -44.6), v(65.0, BROW, -42.4));
    slab(v(55.0, BROW - 5.0, -64.0), v(69.0, BROW + 0.6, -50.0));

    // 서쪽: 통의 여섯 바닥이 한 벌이고, 격자 셋이 저마다 한 벌이다.
    let mid = AXLE + Vec3::X * (LONG[0] + LONG[1]) / 2.0;
    let turned = |stage: &mut dyn FnMut(Vec3, Vec3, Quat) -> usize, k: i32, at: Vec3, half: Vec3| {
        let turn = Quat::from_rotation_x(k as f32 * FRAC_PI_3);
        stage(AXLE.with_x(at.x) + turn * at.with_x(0.0), half, turn)
    };
    let tube: Vec<usize> = (0..6).map(|k| turned(&mut stage, k, Vec3::new(mid.x, -REACH - 0.3, 0.0), Vec3::new((LONG[1] - LONG[0]) / 2.0, 0.3, 3.5))).collect();
    let [wide, tall] = HOLE;
    let side = (6.2 - wide) / 2.0;
    let grates = GRATES.into_iter().zip(HOLES).map(|(x, k)| {
        let x = HALL + x;
        [
            (Vec3::new(x, tall / 2.0, 0.0), Vec3::new(0.15, REACH - tall / 2.0, 6.2)),
            (Vec3::new(x, tall / 2.0 - REACH, wide + side), Vec3::new(0.15, tall / 2.0, side)),
            (Vec3::new(x, tall / 2.0 - REACH, -wide - side), Vec3::new(0.15, tall / 2.0, side)),
        ]
        .map(|(at, half)| turned(&mut stage, k, at, half))
        .to_vec()
    });
    let mut barrel = vec![tube];
    barrel.extend(grates);
    // 격자의 바로 서쪽에 멎어 있는 벽. 문은 늘 밑에 있다.
    for x in GRATES {
        let (x, [wide, tall]) = (HALL + x - 0.5, PORCH);
        for (low, high) in [([tall, -7.0], [12.0, 7.0]), ([0.0, wide], [tall, 7.0]), ([0.0, -7.0], [tall, -wide])] {
            stage(Vec3::new(x, (low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0), Vec3::new(0.2, (high[0] - low[0]) / 2.0, (high[1] - low[1]) / 2.0), Quat::IDENTITY);
        }
    }

    // 동쪽: 멎은 바닥 위에서 쇠우리와 지느러미가 함께 돈다.
    for n in 0..4 {
        stage(FORGE - Vec3::Y * 0.6, Vec3::new(CAGE + 0.6, 0.6, (CAGE + 0.6) * (PI / 8.0).tan()), Quat::from_rotation_y(n as f32 * PI / 4.0));
    }
    let around = |r: f32, deg: f32| Quat::from_rotation_y(deg.to_radians()) * Vec3::X * r;
    let spin = |deg: f32| Quat::from_rotation_y(deg.to_radians());
    let pane = Vec3::new(0.25, 7.0, (CAGE + 0.5) * 10f32.to_radians().tan() + 0.03);
    // 솟은 길은 층계참보다 아주 조금 낮다. 층계참에 선 사람을 밑에서 떠받지 않게 한다.
    // 지느러미가 처음에 동쪽을 보므로 아가리는 서쪽이다.
    let mut cage: Vec<usize> = (-7..=7).map(|n| n as f32 * 20.0).map(|deg| stage(FORGE + around(CAGE + 0.25, deg) + Vec3::Y * 7.0, pane, spin(deg))).collect();
    for deg in [160.0, 180.0, 200.0] {
        cage.push(stage(FORGE + around(CAGE + 0.25, deg) + Vec3::Y * (MOUTH + 4.5), Vec3::new(0.25, 4.5, 1.6), spin(deg)));
    }
    cage.push(stage(FORGE + Vec3::new((FIN[0] + FIN[1]) / 2.0, FIN[2] / 2.0, 0.0), Vec3::new((FIN[1] - FIN[0]) / 2.0, FIN[2] / 2.0, 0.3), Quat::IDENTITY));
    let path: Vec<usize> = (0..10).map(|n| -18.0 - 16.0 * n as f32).map(|deg| stage(FORGE + around(AROUND[0], deg) - Vec3::Y * (0.33 + AROUND[2]), Vec3::new(AROUND[1] / 2.0, 0.3, 1.85), spin(deg))).collect();
    let rest = Quat::from_rotation_x(REST);
    let beam = stage(HINGE + rest * Vec3::new(0.0, -0.3, -BEAM / 2.0), Vec3::new(2.6, 0.3, BEAM / 2.0), rest);

    // 우리의 위는 막혀 있다. 우리의 둘레로 날아 돌아가지도 못한다.
    for n in 0..9 {
        l.blocks.push(Block { center: FORGE + Vec3::Y * 42.0, half: Vec3::new(CAGE + 0.6, 28.0, 1.7), rot: spin(n as f32 * 20.0), look: Look::Unseen });
    }
    let first = l.blocks.len();
    unseen(l, v(105.6, PIT, 5.0), v(106.2, 70.0, south));
    let veils = vec![first];
    unseen(l, v(105.6, PIT, north), v(106.2, 70.0, -5.0));
    // 서쪽 끝의 문벽도 통의 바깥으로 돌아가지 못하게 끝까지 막는다.
    let end = GRATES[2] - 0.5;
    for (low, high) in [([PIT, north], [70.0, -7.0]), ([PIT, 7.0], [70.0, south]), ([12.0, -7.0], [70.0, 7.0]), ([PIT, -7.0], [-1.2, 7.0])] {
        unseen(l, v(end - 0.2, low[0], low[1]), v(end + 0.2, high[0], high[1]));
    }

    let middle = |l: &mut Level, set: usize| {
        let set = &mut l.floor_mut().sets[set];
        (set.value, set.was) = (0.5, 0.5);
    };
    let sets: Vec<usize> = barrel.iter().map(|blocks| l.turning(blocks, Motion::Turn { at: AXLE, axis: Vec3::X, angle: SPAN }, v(52.0, 0.0, 0.0))).collect();
    let cage = l.turning(&cage, Motion::Turn { at: FORGE, axis: Vec3::Y, angle: SPAN }, v(80.0, 0.0, 0.0));
    sets.iter().chain([&cage]).for_each(|&s| middle(l, s));
    let around = l.turning(&path, Motion::Slide(Vec3::Y * AROUND[2]), v(80.0, 0.0, 0.0));
    let ladle = l.turning(&[beam], Motion::Turn { at: HINGE, axis: Vec3::X, angle: LIFT - REST }, v(62.0, 0.0, -10.0));

    let lamps = [v(6.6, 2.4, 0.0), v(118.4, 2.4, 0.0), v(62.0, BROW + 3.0, -60.6)].map(|at| {
        l.switches.push(bell(LAMPS, at, None));
        l.switches.len() - 1
    });
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(LADLE, BOWL, Some(30)) });
    let basin = l.switches.len() - 1;
    l.anchors.push(Hook { pos: tie(0.0), group: None });
    let ring = l.anchors.len() - 1;
    l.floor_mut().heart.arms = Arms { barrel: Rotor { sets, ..Rotor::default() }, cage: Rotor { sets: vec![cage], ..Rotor::default() }, ladle, ring, basin, around, veils, lamps };

    l.add_enemy(EnemyKind::Spiky, v(62.0, BROW + 1.2, -54.0), Vec3::X);
    l.add_enemy(EnemyKind::Chaser, v(9.0, 0.6, 3.0), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(69.0, 0.6, 7.0), Vec3::X);
    blade(l, v(111.0, 0.9, -4.2), v(111.0, 0.9, 4.2), 3.6, 0.5, 0.9);
    for (at, big) in [(v(71.5, 0.8, 6.5), true), (v(7.0, 0.8, -3.5), false), (v(118.5, 0.8, 3.2), false), (v(65.5, BROW + 1.4, -57.0), true)] {
        l.add_fruit(at, big);
    }
    for (from, step, count) in [(v(41.0, 0.7, 0.0), Vec3::X * -2.0, 2), (v(98.0, 0.7, 5.8), Vec3::X * 1.4, 2), (v(98.0, 0.7, -5.8), Vec3::X * 1.4, 2), (v(62.0, BROW + 0.7, -46.0), Vec3::Z * -1.6, 3), (v(60.4, 0.7, -14.0), Vec3::Z * -2.0, 2)] {
        coins(l, from, step, count);
    }
    l.floor_mut().camps.extend([v(55.0, 0.0, 6.0), v(10.0, 0.0, 2.6), v(116.0, 0.0, 2.6), v(59.5, BROW + 0.6, -54.0)]);
    cameras(l);
    l.casting(1);
}

fn cameras(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(HALL + x, y, z);
    let line = |way: Vec3, shot: Shot| View::Chase { way: Way::Line(way.normalize()), shot };
    let [north, south] = DEPTH;
    // 통 속에서는 굴대를 따라 낮게 본다. 도는 격자가 겹겹이 보이고, 어느 구멍이 어디에 있는지 한눈에 든다.
    let deep = Shot { back: 8.5, up: 3.2, ahead: 2.0, aim: 2.6, lens: 66.0, solid: false };
    l.zone(v(17.5, -20.0, -7.0), v(43.0, 12.0, 7.0), line(Vec3::NEG_X, deep));
    l.zone(v(-1.0, -20.0, -12.0), v(47.0, 70.0, 12.0), line(Vec3::new(-1.0, 0.0, -0.35), Shot { back: 14.0, up: 7.0, ahead: 1.0, ..FOLLOW }));
    // 화덕은 위에서 내려다보아야 아가리와 지느러미가 함께 든다.
    let over = Shot { back: 10.5, up: 15.0, ahead: 2.5, aim: 0.0, lens: 64.0, solid: false };
    l.zone(v(86.0, -20.0, -14.0), v(110.0, 70.0, 16.0), line(Vec3::X, over));
    l.zone(v(77.0, -20.0, -12.0), v(125.0, 70.0, 16.0), line(Vec3::new(1.0, 0.0, -0.45), Shot { back: 14.0, up: 8.0, ahead: 1.0, ..FOLLOW }));
    // 국자 앞에서는 다리의 끝과 벼랑이 한 화면에 들고, 벼랑 위에서는 뒤에서 넘겨다본다.
    l.zone(v(50.0, -20.0, north), v(75.0, 70.0, -41.0), line(Vec3::NEG_Z, Shot { back: 12.0, up: 6.0, ..FOLLOW }));
    l.zone(v(50.0, -20.0, -41.0), v(75.0, 70.0, -9.5), line(Vec3::new(-0.45, 0.0, -1.0), Shot { back: 14.0, up: 5.0, ahead: 3.0, aim: 3.0, lens: 66.0, solid: false }));
    l.zone(v(46.0, -20.0, -9.5), v(78.0, 70.0, south), line(Vec3::NEG_Z, Shot { back: 16.0, up: 9.0, lens: 60.0, ..FOLLOW }));
    l.floor_mut().reveals.push((1, View::Fixed(Pose { lens: 74.0, ..Pose::new(v(62.0, 34.0, 33.0), v(62.0, 1.0, -14.0)) })));
}

/// 다리가 `value`만큼 들렸을 때 고리의 자리.
fn tie(value: f32) -> Vec3 {
    HINGE + Quat::from_rotation_x(REST + (LIFT - REST) * value) * Vec3::new(2.1, 0.5, -TIE)
}

/// 벌마다 갈 각도로 한 틱 돌린다. 모두 멎었으면 빠르기가 0이 되고, 반 바퀴를 넘긴 각도는 되감는다.
fn drive(w: &mut World, rotor: &mut Rotor, goals: &[f32]) {
    let off = |w: &World, n: usize| goals[n] - angle(w, rotor.sets[n]);
    if (0..goals.len()).all(|n| off(w, n).abs() < 1e-3) {
        rotor.speed = 0.0;
        if rotor.goal.abs() > PI + 0.01 {
            let back = TAU * rotor.goal.signum();
            rotor.goal -= back;
            for &n in &rotor.sets {
                let set = &mut w.level.floor_mut().sets[n];
                (set.value, set.was) = (set.value - back / SPAN, set.was - back / SPAN);
            }
        }
        return;
    }
    rotor.speed = (rotor.speed + PULL).min(MOST);
    for (n, &set) in rotor.sets.iter().enumerate() {
        let off = off(w, n);
        // 멎을 자리에 가까우면 느려진다. 누가 끼면 `turn`이 멈췄다가 비키는 대로 다시 돈다.
        let step = rotor.speed.min((2.0 * PULL * off.abs()).sqrt()).max(0.0012);
        let to = angle(w, set) + off.clamp(-step, step);
        w.turn(set, 0.5 + to / SPAN);
    }
}

pub(super) fn step(w: &mut World) {
    if w.room() != Some(1) {
        return;
    }
    let mut arms = w.level.floor_mut().heart.arms.clone();
    let lit = [0, 1, 2].map(|n| arms.lit(w, n));
    // 등불을 켠 통은 세 격자의 구멍이 모두 밑으로 모인다.
    let mut goals = vec![arms.barrel.goal; 4];
    if lit[0] {
        (0..3).for_each(|n| goals[n + 1] = near(angle(w, arms.barrel.sets[n + 1]), -(HOLES[n] as f32) * FRAC_PI_3));
    }
    if lit[0] && arms.barrel.goal.abs() > PI + 0.01 {
        // 격자마다 갈 데가 달라 함께 되감지 못하므로 통도 그대로 둔다.
        arms.barrel.goal = angle(w, arms.barrel.sets[0]);
        goals[0] = arms.barrel.goal;
    }
    if !lit[0] || goals.iter().enumerate().any(|(n, g)| (g - angle(w, arms.barrel.sets[n])).abs() > 1e-3) {
        drive(w, &mut arms.barrel, &goals);
    } else {
        arms.barrel.speed = 0.0;
    }
    forge(w, &mut arms, lit[1]);
    ladle(w, &arms, lit[2]);
    w.level.floor_mut().heart.arms = arms;
}

fn forge(w: &mut World, arms: &mut Arms, lit: bool) {
    let tick = w.tick;
    let fin = arms.fin(w);
    let across = Vec3::Y.cross(fin);
    // 이번 틱에 터지는 기름이 지느러미의 어느 쪽에 있는지. 터진 쪽의 반대로 밀린다.
    let pushed = |at: Vec3| {
        let off = at - FORGE;
        (off.y < FIN[2] + 1.0 && (0.5..CAGE).contains(&off.dot(fin)) && off.dot(across).abs() < KICK).then(|| if off.dot(across) > 0.0 { -1.0 } else { 1.0 })
    };
    let kick = w.level.floor_mut().spells.oils.iter().filter(|o| o.fuse.is_some_and(|f| f <= tick + 1)).find_map(|o| pushed(o.at));
    if let Some(way) = kick.filter(|_| arms.cage.speed == 0.0) {
        arms.cage.goal += way * FRAC_PI_2;
        w.notify(Event::Cue(SLAM), FORGE + fin * 5.0);
        w.notify(Event::Cue(LOOSE), FORGE);
    }
    // 아무도 속이나 건너편에 없으면 아가리를 돌려놓는다. 떨어진 사람이 다시 들어올 수 있다.
    let past = |p: &crate::Player| p.active() && ((p.pos - FORGE).with_y(0.0).length() < CAGE + 2.0 || p.pos.x > FORGE.x + CAGE);
    if !w.players.iter().flatten().any(past) {
        arms.cage.goal = near(arms.cage.goal, 0.0);
    }
    let goal = arms.cage.goal;
    drive(w, &mut arms.cage, &[goal]);
    if lit {
        arms.veils.iter().for_each(|&b| w.level.blocks[b].remove());
        w.turn_to(arms.around, 1.0, 110);
    }
}

fn ladle(w: &mut World, arms: &Arms, lit: bool) {
    let tick = w.tick;
    let until = w.level.switches[arms.basin].on_until;
    // 물을 채운 사람도 뒤따라 오를 수 있게 천천히 샌다.
    let full = until > 0 && until.saturating_add(480) >= tick;
    let value = w.level.floor_mut().sets[arms.ladle].value;
    let roped = w.level.floor_mut().spells.vine.as_ref().is_some_and(|v| v.until > tick && v.tip.distance(tie(value)) < 0.05);
    match (lit || full, roped) {
        (true, _) => _ = w.turn_to(arms.ladle, 1.0, 110),
        // 덩굴로 매면 들린 채로 멎는다.
        (false, true) => {}
        (false, false) => _ = w.turn_to(arms.ladle, 0.0, 200),
    }
    let at = tie(w.level.floor_mut().sets[arms.ladle].value);
    w.level.anchors[arms.ring].pos = at;
    if roped && let Some(vine) = &mut w.level.floor_mut().spells.vine {
        vine.tip = at;
    }
}

/// `i`번이 통의 바닥을 밟았다. 세게 밟으면 밟은 쪽으로 60도 구른다.
pub(super) fn deed(w: &mut World, i: usize, deed: Deed) {
    let force = match deed {
        Deed::Pound => slam::THUD,
        // 1P에게는 내려찍기가 있으므로 뛰어내린 것으로는 굴리지 않는다.
        Deed::Land(speed) if i == 1 => speed,
        _ => 0.0,
    };
    let Some(pos) = w.players[i].as_ref().filter(|_| force > slam::TAP).map(|p| p.pos) else { return };
    let floor = w.level.floor.as_ref().expect("층 안이다");
    let arms = &floor.heart.arms;
    let on = floor.sets[arms.barrel.sets[0]].blocks.iter().any(|b| w.level.blocks[b.0].holds(pos));
    if !on || arms.barrel.speed != 0.0 || arms.lit(w, 0) {
        return;
    }
    let hard = force >= slam::THUD;
    if hard {
        w.level.floor_mut().heart.arms.barrel.goal += FRAC_PI_3 * if pos.z > 0.0 { 1.0 } else { -1.0 };
        w.notify(Event::Cue(LOOSE), Vec3::new(pos.x, 0.0, AXLE.z));
    }
    w.notify(Event::Cue(if hard { SLAM } else { CREAK }), pos - Vec3::Y * RADIUS);
}

impl super::bot::Heart<'_> {
    pub(super) fn hall(&self) -> crate::Input {
        let (p, w, side, i) = (self.b.p, self.b.w, self.lane(), self.b.i);
        let feet = self.b.feet();
        let (x, z) = (feet.x - HALL, feet.z);
        let go = |x: f32, y: f32, z: f32| self.b.go(HALL + x, y, z);
        let arms = &self.floor.heart.arms;
        let next = (0..3).find(|&n| !arms.lit(w, n));
        let mate = w.players[1 - i].as_ref().filter(|m| m.active());
        if x < 47.0 {
            if next != Some(0) {
                return if x < 17.5 && z.abs() > 1.0 { go(14.0, 0.0, 0.0) } else { go(x + 4.0, 0.0, 0.0) };
            }
            if x < GRATES[2] - 0.8 {
                return self.ring_bell(Vec3::new(HALL + 10.8, 0.0, side), w.level.switches[arms.lamps[0]].pos);
            }
            let Some(n) = GRATES.iter().position(|&g| x > g - 1.0) else { return go(12.0, 0.0, 0.0) };
            let short = arms.short(w, n);
            if short.abs() < 0.02 || x < GRATES[n] + 0.6 {
                return if z.abs() > 0.9 && x > GRATES[n] + 1.0 { go(GRATES[n] + 1.6, 0.0, 0.0) } else { self.b.walk(Vec3::new(HALL + GRATES[n] - 2.4, 0.0, 0.0)) };
            }
            // 뒤에 있는 사람이 굴리고, 한 칸에 있으면 1P가 굴린다. 앞선 사람은 짝이 따라오기를 기다린다.
            let far = |x: f32| GRATES.iter().take_while(|&&g| x < g - 1.0).count() as i32 - (x > 43.5) as i32;
            let (mine, his) = (far(x), mate.map(|m| far(m.pos.x - HALL)));
            let leads = his.is_none_or(|h| h > mine || h == mine && i == 0);
            let spot = Vec3::new(HALL + GRATES[n] + if leads { 4.6 } else { 2.6 }, 0.0, if leads { short.signum() * 1.7 } else { 0.0 });
            if !leads || p.ground.is_some() && (p.pos - spot).with_y(0.0).length() > 0.9 || p.ground.is_none() && (p.pos - spot).with_y(0.0).length() > 2.0 {
                return self.b.walk(spot);
            }
            return self.thump(arms.barrel.speed == 0.0);
        }
        if x > 77.0 {
            return self.forge(next, mate);
        }
        if z < -13.0 {
            let bell = w.level.switches[arms.lamps[2]].pos;
            return match z {
                _ if next != Some(2) => go(62.0, if z < -42.0 { BROW } else { 0.0 }, z + 6.0),
                ..-49.5 => self.ring_bell(Vec3::new(HALL + 62.0 + side, BROW + 0.6, -55.0), bell),
                ..-41.0 => self.leap(Vec3::new(HALL + 62.0 + side * 0.6, BROW + if z < -47.0 { 0.6 } else { 0.0 }, z - 4.0)),
                _ if self.floor.sets[arms.ladle].value < 0.97 && z > -20.0 && (i == 1 || w.solo()) => if w.solo() { self.pour() } else { go(62.0, 0.0, -16.0) },
                -20.0.. if i == 0 && self.floor.sets[arms.ladle].value < 0.97 => self.pour(),
                -40.6.. => self.b.walk(Vec3::new(HALL + 62.0, 0.0, z - 4.0)),
                _ => self.leap(Vec3::new(HALL + 62.0, BROW, -44.5)),
            };
        }
        match next {
            Some(0) => go(45.0, 0.0, side * 0.8),
            Some(1) => go(79.0, 0.0, side * 0.8),
            Some(_) if (i == 0 || w.solo()) && self.floor.sets[arms.ladle].value < 0.99 => self.pour(),
            Some(_) => go(62.0, 0.0, -15.0),
            None if z > -6.0 => go(53.5, 0.0, -7.0),
            None => go(53.5, 0.0, -7.4),
        }
    }

    /// 네거리의 끝에서 그릇에 물을 붓는다.
    fn pour(&self) -> crate::Input {
        let stand = Vec3::new(HALL + 65.6, 0.0, -11.4);
        self.b.stance(stand, (BOWL - stand).with_y(0.0).normalize(), Spell::Jet)
    }

    /// 화덕: 지느러미의 한쪽에 기름을 바르고 짝이 불씨를 던진다. 돌아오는 길은 솟은 다리로 돈다.
    fn forge(&self, next: Option<usize>, mate: Option<&crate::Player>) -> crate::Input {
        let (p, w, side) = (self.b.p, self.b.w, self.lane());
        let arms = &self.floor.heart.arms;
        let feet = self.b.feet();
        let off = (feet - FORGE).with_y(0.0);
        let (x, z) = (feet.x - HALL, feet.z);
        let inside = off.length() < CAGE + 0.2;
        let (fin, still) = (arms.fin(w), arms.cage.speed == 0.0);
        let across = Vec3::Y.cross(fin);
        let mouth = -fin;
        // 순서가 아니어도 이미 들어섰으면 여기 등불부터 켠다.
        if arms.lit(w, 1) || next != Some(1) && x < 89.0 {
            if inside {
                return if still && mouth.x.abs() > 0.9 { self.b.walk(FORGE + mouth * if z.abs() < 1.4 { 11.0 } else { 5.0 }) } else { self.b.walk(FORGE + mouth * 5.0) };
            }
            if x < 89.0 && z.abs() < 4.6 {
                return self.b.go(HALL + 72.0, 0.0, 0.0);
            }
            // 남쪽으로 솟은 길을 따라 돈다.
            let deg = z.atan2(feet.x - FORGE.x).to_degrees();
            if self.floor.sets[arms.around].value < 1.0 || deg < 40.0 && off.length() > 12.2 {
                return self.b.go(HALL + 108.6, 0.0, 3.8);
            }
            let to = (deg + 18.0).to_radians();
            return if deg > 160.0 { self.b.go(HALL + 86.0, 0.0, 1.0) } else { self.b.walk(FORGE + Vec3::new(to.cos(), 0.0, to.sin()) * AROUND[0]) };
        }
        if x > FORGE.x - HALL + CAGE - 0.4 {
            return if x < 112.5 { self.b.go(HALL + 113.4, 0.0, side) } else { self.ring_bell(Vec3::new(HALL + 114.0, 0.0, side), w.level.switches[arms.lamps[1]].pos) };
        }
        if !inside {
            return if mouth.x < -0.98 { self.b.walk(Vec3::new(FORGE.x - 4.0, 0.0, if x < 86.0 { 0.0 } else { z.clamp(-1.0, 1.0) })) } else { self.b.go(HALL + 85.0, 0.0, side) };
        }
        if mouth.x > 0.98 && still {
            return if z.abs() > 1.4 { self.b.walk(FORGE + Vec3::new(4.6, 0.0, 0.0)) } else { self.b.walk(FORGE + Vec3::X * 12.0) };
        }
        let waits = mate.is_some_and(|m| (m.pos - FORGE).with_y(0.0).length() > CAGE - 0.5 && m.pos.x < FORGE.x && m.pos.x > HALL + 60.0);
        let oil = self.floor.spells.oils.iter().find(|o| (o.at - FORGE).with_y(0.0).length() < CAGE && (o.at - FORGE).dot(fin) > 0.5 && (o.at - FORGE).dot(across).abs() < KICK - 0.3);
        // 늘 지느러미의 같은 쪽에서 밀어야 되돌아가지 않는다.
        let stand = FORGE + fin * 4.8 - across * 4.6;
        match oil {
            _ if !still || waits => self.b.walk(FORGE - across * 4.4 - fin * side * 1.2),
            None if self.b.casts(Spell::Oil) => self.b.stance(stand, across, Spell::Oil),
            None => self.b.walk(FORGE - across * 5.0 - fin * 1.2),
            Some(oil) if self.b.casts(Spell::Ember) && p.ground.is_some() => {
                let from = FORGE - across * 5.0 - fin * 1.0;
                self.b.stance(from, (oil.at - from).with_y(0.0).normalize(), Spell::Ember)
            }
            Some(_) => self.b.walk(FORGE - across * 5.0 - fin * 3.0),
        }
    }
}
