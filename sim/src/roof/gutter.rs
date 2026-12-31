//! 둘째 방 "물계단". 무너진 둥근 탑의 두 겹 돌벽에 빗물이 흐르는 돌길이 감겨 있고, 둘은 물을 거슬러 오른다.
//!
//! 처음부터 보이는 것은 물막 뒤에 불이 켜진 성문이다. 장치의 규칙은 하나다: 물은 가장 낮은 데로 나간다. 바람바퀴를 돌리면 수문이 들려 물이 돌짐승의 입으로 빠지고, 그 아래의 길이 마른다.
//! 자리는 모두 탑의 가운데 `AXIS`에서 잰다. 각은 첫 방처럼 동쪽이 0도이고 북쪽으로 잰다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};

use super::{BELFRY, END, HALF, SHOT, SPANS, UNDER, board, camp, face, lie, walls, ways};
use crate::camera::{Shot, View, Way};
use crate::level::{Block, Level, Look, Switch, SwitchKind};
use crate::rooms::{Bot, bell, slide};
use crate::rpg::{Element, Event, Skill};
use crate::spell::Spell;
use crate::{DT, Input, RADIUS, World};

pub const AXIS: Vec3 = Vec3::new(120.0, 0.0, 0.0);
/// 아래층과 위층의 길 가운데의 반지름.
pub const LOWER: f32 = 30.0;
pub const UPPER: f32 = 20.0;
/// 트인 쪽의 돌턱의 높이와 두께. 걸어서는 넘지 못한다.
pub const LIP: [f32; 2] = [0.35, 0.35];
/// 위층의 안쪽 벽이 도는 돌아드는 모서리의 가운데와 반지름.
pub const STUB: (Vec3, f32) = (Vec3::new(-6.0, 0.0, -10.39), 5.6);
/// 성문 앞마당의 북서쪽과 남동쪽 귀퉁이와 높이. 문 안까지 이어진 바닥이다.
pub const PLAZA: [Vec3; 2] = [Vec3::new(-19.5, 30.0, -14.0), Vec3::new(-11.0, 30.0, 12.0)];

pub const WIND: usize = 7;
/// 첫 수문과 문 위의 수문. 물받이의 물이 빠지는 정도는 이 번호의 문이 열린 정도 하나다.
pub const LOW: usize = 8;
pub const HIGH: usize = 9;
pub(super) const DOOR: usize = 10;
/// 바람을 배우는 작은 바퀴와, 두 바람바퀴의 굴대. 굴대는 z를 따른다.
pub const GEAR: Vec3 = Vec3::new(-14.0, 24.0, -42.0);
pub const HUBS: [(usize, Vec3); 2] = [(LOW, Vec3::new(32.6, 23.7, 7.6)), (HIGH, Vec3::new(-14.0, 34.35, 3.9))];
/// 쏟아지는 물의 발치. 둘 다 북쪽으로 흐른다.
pub const TORRENTS: [(usize, Vec3); 2] = [(LOW, Vec3::new(30.0, 20.0, 0.0)), (HIGH, Vec3::new(-14.0, 30.0, 0.0))];
/// 물이 미는 빠르기(m/s)와, 그 힘이 다 실리는 깊이와 물이 끝나는 깊이. 달리는 사람은 그 앞에서 제자리걸음을 한다.
const RUSH: [f32; 3] = [16.0, 1.5, 2.2];
/// 이만큼 내려서는 것은 떨어진 것이 아니다. 턱 위에 남은 사람이 짝에게 뛰어내린다.
const DROP: f32 = 4.8;

pub fn spot(r: f32, a: f32, y: f32) -> Vec3 {
    super::spot(r, a, y) - super::AXIS + AXIS
}

fn on(x: f32, y: f32, z: f32) -> Vec3 {
    AXIS + Vec3::new(x, y, z)
}

/// 두 점 사이를 `count`로 나눈 점들.
fn line(from: Vec3, to: Vec3, count: usize) -> Vec<Vec3> {
    (0..=count).map(|k| from.lerp(to, k as f32 / count as f32)).collect()
}

/// `middle`을 도는 점들. `step`도마다 하나다.
fn arc(middle: Vec3, r: f32, [from, to]: [f32; 2], [low, high]: [f32; 2], step: f32) -> Vec<Vec3> {
    let ends = line(Vec3::new(from, low, 0.0), Vec3::new(to, high, 0.0), ((to - from).abs() / step).round() as usize);
    ends.into_iter().map(|p| middle + spot(r, p.x, p.y)).collect()
}

/// 이어진 돌길의 토막들과 벽이 선 쪽. 토막의 끝과 다음 토막의 처음은 같거나, 둑과 턱에서는 바로 그 위다.
fn runs() -> [(Vec<Vec3>, f32); 12] {
    let turn = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    [
        (line(on(-14.0, 24.0, -47.0), on(-14.0, 21.0, -35.1), 4), 0.0),
        (arc(turn(-8.0, -35.1), 6.0, [180.0, 282.84], [21.0, 17.0], 9.0), 0.0),
        (arc(Vec3::ZERO, LOWER, [102.84, 60.0], [17.0, 17.8], 6.0), 1.0),
        (arc(Vec3::ZERO, LOWER, [60.0, 0.0], [19.0, 20.0], 6.0), 1.0),
        (line(on(30.0, 20.0, 0.0), on(30.0, 22.2, 4.5), 1), 1.0),
        (line(on(30.0, 22.2, 4.5), on(30.0, 22.3, 8.0), 1), 0.0),
        (arc(turn(25.0, 8.0), 5.0, [0.0, -180.0], [22.3, 22.8], 12.0), 0.0),
        (line(on(20.0, 22.8, 8.0), on(20.0, 23.0, 0.0), 3), 0.0),
        (arc(Vec3::ZERO, UPPER, [0.0, 60.0], [23.0, 24.0], 7.5), -1.0),
        (arc(Vec3::ZERO, UPPER, [60.0, 95.0], [28.0, 28.4], 7.5), -1.0),
        (arc(Vec3::ZERO, UPPER, [95.0, 120.0], [29.6, 30.0], 7.5), -1.0),
        (arc(STUB.0, 8.0, [120.0, 180.0], [30.0, 30.0], 10.0), -1.0),
    ]
}

/// 홍예에서 성문 안까지의 길. 곧게 선 마디는 둑과 턱이다. 화면이 따르는 선일 뿐이라 그림은 `lanes`를 따른다.
pub static ROAD: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let mut road = vec![on(-14.0, 24.0, -60.0)];
    road.extend(runs().into_iter().flat_map(|r| r.0));
    // 턱 밑의 길은 한 높이로 적는다. 그대로 적으면 뛰어오른 사람에게 등 뒤의 비탈 위나 벽 너머로 마주 오는 위층이 더 가까워 화면이 뒤로 돈다.
    let ledge = steps()[1].0.y;
    road.iter_mut().filter(|p| p.y < ledge + 1.0).for_each(|p| p.y = ledge);
    road.extend([on(-14.0, 30.0, 2.1), on(-14.0, 30.0, 9.6)]);
    road.dedup_by(|a, b| a.distance(*b) < 0.01);
    road
});

/// 돌길의 널 한 장마다의 두 끝과 벽이 선 쪽(오른쪽이 1, 왼쪽이 -1, 양쪽이 트였으면 0). 반폭은 `HALF`다.
pub fn lanes() -> impl Iterator<Item = ([Vec3; 2], f32)> {
    runs().into_iter().flat_map(|(run, wall)| run.windows(2).map(|p| ([p[0], p[1]], wall)).collect::<Vec<_>>())
}

/// 트인 가장자리마다의 돌턱의 밑면 가운데 두 끝. 앞마당 안으로 들어온 길에는 두지 않는다.
pub fn lips() -> impl Iterator<Item = [Vec3; 2]> {
    let [low, high] = PLAZA.map(|p| p + AXIS);
    let off = HALF + LIP[1] / 2.0;
    let within = move |p: Vec3| p.y > 29.5 && p.cmpge(low.with_y(0.0)).all() && p.x < high.x && p.z < high.z;
    let sides = lanes().flat_map(move |([a, b], wall)| {
        let right = (b - a).with_y(0.0).normalize().cross(Vec3::Y) * off;
        [1.0, -1.0].into_iter().filter(move |side| *side != wall).map(move |side| [a + right * side, b + right * side])
    });
    let yard = [
        [on(-14.0 - off, 24.0, -61.0), on(-14.0 - off, 24.0, -47.0)],
        [on(-14.0 + off, 24.0, -61.0), on(-14.0 + off, 24.0, -47.0)],
        [on(-19.3, 30.0, -14.0), on(-19.3, 30.0, 2.1)],
        [on(-19.5, 30.0, -13.8), on(-16.2, 30.0, -13.8)],
        [on(-11.2, 30.0, -9.0), on(-11.2, 30.0, 2.1)],
        // 돌계단의 벽은 물이 쏟아지는 데까지만 섰다.
        [on(30.0 - off, 20.0 + 2.5 * 2.2 / 4.5, 2.5), on(30.0 - off, 22.2, 4.5)],
    ];
    sides.filter(move |p| !within(p[0].midpoint(p[1]))).chain(yard)
}

/// 물이 넘는 두 둑과 그 사이의 높은 턱. 밑동의 가운데와 높이와 오르는 쪽이다.
pub fn steps() -> [(Vec3, f32, Vec3); 3] {
    [(spot(LOWER, 60.0, 17.8), 1.2, -ways(60.0)[0]), (spot(UPPER, 60.0, 24.0), 4.0, ways(60.0)[0]), (spot(UPPER, 95.0, 28.4), 1.2, ways(95.0)[0])]
}

/// 아래층 안쪽 벽의 윗면. 회오리에 뜬 채 짝의 돌풍에 실려도(몸이 길에서 8.5m) 올라서지 못한다. 벽 위에 서면 한 번 더 떠서 위층으로 건너간다.
pub fn rim(a: f32) -> f32 {
    if a < 20.0 { 30.0 } else { 28.5 }
}

/// 위층 안쪽 벽의 무너진 윗면.
pub fn crown(a: f32) -> f32 {
    38.0 + 2.4 * (a * 0.13).sin() + 1.5 * (a * 0.41).cos()
}

/// 아래의 쇠바퀴 곁에 선 등. 바퀴를 돌린 바람에 꺼졌다가 저절로 다시 붙는다.
pub const LAMP: Vec3 = Vec3::new(27.42, 22.6, 5.2);

/// 이정표의 등이 선 자리. 길의 안쪽 옆이다.
pub fn lanterns() -> [Vec3; 3] {
    [on(-16.0, 24.0, -46.0), spot(18.1, 10.0, 23.0 + 1.0 / 6.0), spot(18.1, 80.0, 28.0 + 0.4 * 20.0 / 35.0)]
}

fn road(shot: Shot) -> View {
    View::Chase { way: Way::Road(&ROAD), shot }
}

/// `middle`을 두르는 벽. `tall`은 각에서 잰 밑과 윗면이다.
fn ring(l: &mut Level, middle: Vec3, [near, far]: [f32; 2], [from, to]: [f32; 2], tall: impl Fn(f32) -> [f32; 2]) {
    let count = ((to - from) / 6.0).round();
    let step = (to - from) / count;
    for k in 0..count as usize {
        let a = from + (k as f32 + 0.5) * step;
        let [low, high] = tall(a);
        let half = Vec3::new((far - near) / 2.0, (high - low) / 2.0, far * (step.to_radians() / 2.0).tan());
        l.blocks.push(Block { center: middle + spot((near + far) / 2.0, a, (low + high) / 2.0), half, rot: Quat::from_rotation_y(a.to_radians()), look: Look::Stage });
    }
}

pub(super) fn level(l: &mut Level) {
    let v = Vec3::new;
    let wall = |l: &mut Level, from: Vec3, to: Vec3, look: Look| l.wall(from + AXIS, to + AXIS, look);
    // 홍예의 바위 턱. 뒤는 바위에 막혔다.
    wall(l, v(-16.4, 23.0, -61.0), v(-11.6, 24.0, -47.0), Look::Stage);
    wall(l, v(-19.0, 8.0, -65.0), v(-9.0, 34.0, -61.0), Look::Stage);
    // 홍예를 메운 낮은 돌더미. 바위에 등을 대고 서면 눈이 바위에 묻혀, 그만큼 앞에서 멈춰 세운다. 넘어가지도 못한다.
    wall(l, v(-16.4, 24.0, -61.0), v(-11.6, 25.0, -55.0), Look::Unseen);
    wall(l, v(-16.4, 25.0, -55.4), v(-11.6, 34.0, -55.0), Look::Barrier);
    for (run, _) in runs() {
        // 곧은 토막은 겹치지 않는다. 비탈 끝에 겹친 널은 걷는 발에 걸리는 턱이 된다.
        let bends = (run[1] - run[0]).angle_between(run[run.len() - 1] - run[run.len() - 2]) > 0.01;
        for ends in run.windows(2) {
            board(l, [ends[0], ends[1]], HALF, if bends { 0.22 } else { 0.0 }, Look::Stage);
        }
    }
    for [a, b] in lips() {
        let (middle, rot, long) = lie([a, b]);
        // 굽이의 바깥쪽 모서리까지 맞닿게 조금 길다.
        l.blocks.push(Block { center: middle + Vec3::Y * LIP[0] / 2.0, half: v(long / 2.0 + 0.3, LIP[0] / 2.0, LIP[1] / 2.0), rot, look: Look::Unseen });
    }
    for (foot, high, way) in steps() {
        let half = v(HALF, high / 2.0, 0.26);
        l.blocks.push(Block { center: foot + way * 0.04 + Vec3::Y * (high / 2.0 - 0.01), half, rot: Quat::from_rotation_y(face(way)), look: Look::Stage });
    }

    // 두 겹의 벽. 사이는 바닥 없이 뚫려 있다.
    ring(l, Vec3::ZERO, [26.7, 27.6], [0.0, 102.84], |a| [0.0, rim(a)]);
    wall(l, v(26.7, 0.0, 0.0), v(27.6, 30.0, 2.5), Look::Stage);
    ring(l, Vec3::ZERO, [21.8, 22.4], [0.0, 120.0], |a| [0.0, if a < 60.0 { 22.5 } else { 27.5 }]);
    ring(l, Vec3::ZERO, [16.6, 17.6], [-5.0, 120.0], |a| [0.0, crown(a)]);
    ring(l, STUB.0, [STUB.1 - 1.0, STUB.1], [112.0, 200.0], |_| [0.0, 33.4]);

    // 성문. 문 위의 물받이는 앞의 턱이 바퀴의 굴대보다 조금 높아, 마당에서는 바퀴를 불 수 없다.
    let [low, high] = PLAZA;
    wall(l, low - Vec3::Y, high, Look::Stage);
    for (from, to) in [
        (v(-20.0, 30.0, 4.6), v(-15.7, 37.0, 12.0)),
        (v(-12.3, 30.0, 4.6), v(-8.0, 37.0, 12.0)),
        (v(-20.0, 33.15, 4.6), v(-8.0, 46.0, 6.0)),
        // 문 안은 문보다 높다. 뛰어도 눈이 천장에 묻히지 않는다.
        (v(-20.0, 37.0, 6.0), v(-8.0, 37.6, 12.0)),
        (v(-20.0, 30.0, 12.0), v(-8.0, 37.6, 12.6)),
        (v(-20.0, 30.0, 2.1), v(-15.7, 33.15, 4.6)),
        (v(-12.3, 30.0, 2.1), v(-8.0, 33.15, 4.6)),
        (v(-20.0, 33.15, 2.6), v(-19.6, 38.5, 4.6)),
        (v(-11.6, 33.15, 2.6), v(-8.0, 38.5, 4.6)),
        (v(-19.6, 33.15, 2.6), v(-11.6, 33.4, 4.6)),
        (v(-19.6, 33.15, 2.6), v(-11.6, 34.4, 2.9)),
    ] {
        wall(l, from, to, Look::Stage);
    }

    l.switch(SwitchKind::Orb(Skill::Wind), WIND, AXIS + GEAR);
    for (group, hub) in HUBS {
        l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(group, AXIS + hub, None) });
    }
    // 물이 쏟아지는 동안 그 뒤를 막는다. 첫 것은 떠오른 사람이 벽을 넘어 돌아가지 못하게 벽 너머까지 뻗었다. 수문과 밧줄과 물과 등불이 모두 이 문이 열린 정도를 따른다.
    for (group, from, to, sink) in [(LOW, v(23.0, 20.0, 2.1), v(36.0, 29.0, 2.5), 9.6), (HIGH, v(-20.0, 30.0, 2.1), v(-8.0, 33.15, 2.5), 3.5)] {
        let block = wall(l, from, to, Look::Barrier);
        slide(l, group, block, Vec3::NEG_Y * sink, true);
    }
    // 바퀴를 두른 참나무 틀. 떠오른 사람이 물받이에 들어가지 않게 물이 마른 뒤에도 남고, 바람은 지난다.
    wall(l, v(-20.0, 33.15, 2.1), v(-8.0, 38.5, 2.5), Look::Barrier);
    l.switch(SwitchKind::Landing, DOOR, on(-14.0, 30.0, 7.5));

    // 동전은 둑을 넘을 자리와, 물 뒤로 이어지는 길을 알려 준다.
    let weirs = [steps()[0], steps()[2]].map(|(foot, high, _)| foot + Vec3::Y * (high + 1.0));
    let stair = [2.8, 3.5, 4.2].map(|z| on(30.0, 20.0 + z * 2.2 / 4.5 + 0.9, z));
    let rest = [spot(UPPER, 64.0, 28.9), on(-14.0, 30.9, 5.2), on(-14.0, 30.9, 7.0)];
    let camps = [on(-14.0, 24.0, -47.0), spot(UPPER, 10.0, lanterns()[1].y), spot(UPPER, 80.0, lanterns()[2].y)].map(camp);
    let ([_, tower], g) = (walls(), ways(END)[0]);
    l.passage([(tower.with_y(BELFRY) + g * 17.0, -g), (on(-14.0, 24.0, -49.4), Vec3::Z)], None, Some(super::OUT));
    l.casting(1);
    let floor = l.floor_mut();
    floor.coins.extend(weirs.into_iter().chain(stair).chain(rest));
    floor.camps.extend(camps);
    floor.only = Some(Element::Wind);

    // 좁은 문 안에서는 가장자리에 붙어도 눈이 옆벽에 묻히지 않게 곧게 본다.
    l.shot(on(-17.0, 29.5, 2.2), on(-11.0, 33.1, 12.0), View::Chase { way: Way::Line(Vec3::Z), shot: Shot { up: 0.9, ..UNDER } });
    l.shot(on(-45.0, 10.0, -66.0), on(45.0, 60.0, 20.0), road(SHOT));
    [LOW, HIGH, super::OUT].into_iter().for_each(|group| l.beat(group, 0, road(SHOT)));
    // 물막 뒤의 성문을 본 다음, 홍예를 나온 두 사람의 등 뒤로 물러난다.
    let wake = on(-14.0, 24.0 + RADIUS, -48.2);
    let play = road(SHOT).pose(wake, Vec3::Z);
    l.floor_mut().reveals.push((1, View::Rail { run: [Vec3::ZERO; 2], eye: [on(-14.0, 37.0, -16.0), play.eye], look: [on(-15.0, 34.0, 4.0), play.target], lens: play.lens }));
}

/// `group`의 물길이 열린 정도. 0이면 쏟아지고 1이면 말랐다.
pub fn dry(l: &Level, group: usize) -> f32 {
    l.gates.iter().find(|g| g.group == group).map_or(0.0, |g| g.t)
}

/// 이 방에 있는지. 셋째 방도 동쪽이라 두 끝을 다 본다.
fn here(p: Vec3) -> bool {
    (SPANS[1][0]..SPANS[2][0]).contains(&p.x)
}

/// 떨어지는 것이 아니라 바로 밑의 길로 내려서는 중인지.
pub(super) fn lands(l: &Level, p: Vec3, from: f32) -> bool {
    here(p) && l.ground_below(p).is_some_and(|g| p.y - g.dist > from - DROP)
}

/// 쏟아지는 물로 밀어내고, 문에 다 들어오면 다락으로 데려간다.
pub(super) fn step(w: &mut World) {
    let doors = TORRENTS.map(|(group, foot)| (dry(&w.level, group), foot + AXIS));
    for p in w.players.iter_mut().flatten().filter(|p| p.active()) {
        for (dry, foot) in doors {
            let to = p.pos - foot;
            if (0.0..RUSH[2]).contains(&to.z) && to.x.abs() < 3.0 && (0.0..3.5).contains(&to.y) {
                // 가장자리에서 튕기며 떨리지 않게 깊을수록 세게 민다. 화면은 밀린 만큼도 이어 그린다.
                let by = Vec3::NEG_Z * RUSH[0] * (to.z / RUSH[1]).min(1.0) * (1.0 - dry) * DT;
                p.pos += by;
                p.borne += by;
            }
        }
    }
    // 문이 열리면 그 앞의 회오리도 잦아들어, 들어가려는 사람을 다시 띄우지 않는다.
    let whirl = &mut w.level.floor_mut().spells.whirl;
    if doors[1].0 > 0.0 && whirl.as_ref().is_some_and(|x| x.wind.pos.distance(doors[1].1) < 4.0) {
        *whirl = None;
    }
    // 바퀴를 뛰어넘어도 바람은 배운다. 그러지 않으면 물 앞에서 되돌아와야 한다.
    if w.players.iter().flatten().any(|p| p.active() && here(p.pos) && p.pos.z > GEAR.z + 1.0)
        && let Some(s) = w.level.switches.iter_mut().find(|s| s.group == WIND && s.on_until == 0)
    {
        s.on_until = u32::MAX;
        let at = s.pos;
        w.party.learn(Skill::Wind);
        w.notify(Event::Learned(Skill::Wind), at);
    }
    if w.players.iter().flatten().all(|p| p.active() && here(p.pos) && p.pos.z > 6.5 && p.pos.y > 29.0) {
        w.level.switches.iter_mut().filter(|s| s.group == DOOR).for_each(|s| s.on_until = u32::MAX);
        w.go(crate::shop::Way::Passage(1, 1), Vec3::INFINITY, Vec3::Z);
    }
}

/// 앞을 누른 채 물과 턱 앞에서 쓰는 스킬. 둘이면 회오리는 짝이 곁에 있거나 이미 위에 올라가 있을 때만 세운다.
pub(super) fn spells(w: &World, i: usize) -> Input {
    let Some(p) = w.players[i].as_ref().filter(|p| p.active()) else { return Input::default() };
    let b = Bot::new(w, i, p);
    let at = p.pos - AXIS;
    let shut = |group: usize| dry(&w.level, group) == 0.0;
    let below = |foot: Vec3, reach: f32| (at - foot).with_y(0.0).length() < reach;
    let sluice = shut(HIGH) && at.z > 0.8 && (at.x + 14.0).abs() < 3.0;
    let ledge = at.y < 25.0 && below(steps()[1].0 - AXIS, 2.6);
    let mate = w.players[1 - i].as_ref().is_none_or(|m| (m.pos - p.pos).with_y(0.0).length() < 1.4 || m.pos.y > p.pos.y + 3.0);
    if b.casts(Spell::Whirl) && p.ground.is_some() && mate && p.pos.distance(p.prev_pos) < 0.05 && (sluice || ledge) && b.whirl(b.feet()).is_none() {
        return b.cast(Spell::Whirl, true);
    }
    let stair = shut(LOW) && at.z > 0.6 && at.x > 27.6 && at.y < 24.0;
    if b.casts(Spell::Gust) && p.facing.z > 0.95 && (stair || sluice && (34.8..36.8).contains(&at.y)) {
        return b.cast(Spell::Gust, true);
    }
    Input::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::Place;

    /// 둘째 방에서 깨어난 사람들.
    fn enter(players: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Roof));
        w.story = false;
        w.level.floor_mut().camp = Some(4);
        w.level.floor_mut().visited = vec![true; 4];
        players.iter().for_each(|&i| w.join(i));
        w.cut_cameras();
        w
    }

    /// `at`에 `to`를 보고 세운다. 자리는 탑의 가운데에서 잰 발이다.
    fn seat(w: &mut World, i: usize, at: Vec3, to: Vec3) {
        w.players[i].as_mut().unwrap().seat(AXIS + at + Vec3::Y * RADIUS, to);
    }

    fn body(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos - AXIS
    }

    fn learned(players: &[usize]) -> World {
        let mut w = enter(players);
        w.party.learn(Skill::Wind);
        // 배우는 장면은 이미 보았다.
        w.level.switches.iter_mut().filter(|s| s.group == WIND).for_each(|s| s.on_until = u32::MAX);
        w
    }

    fn open(w: &mut World, groups: &[usize]) {
        w.level.switches.iter_mut().filter(|s| groups.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        (0..60).for_each(|_| w.step([Input::IDLE; 2]));
    }

    const AHEAD: Input = Input { stick: glam::Vec2::Y, ..Input::IDLE };
    const GUST: Input = Input { spell: true, ..AHEAD };

    /// 물이 마른 길은 앞을 누르고 뛰기만 하면 턱 밑까지, 턱 위에서 문 안까지 간다.
    #[test]
    fn dry_water_leaves_only_running_and_hopping() {
        for (camp, end) in [(4, steps()[1].0), (6, on(-14.0, 30.0, 7.5))] {
            let mut w = learned(&[]);
            w.level.floor_mut().camp = Some(camp);
            w.join(0);
            w.cut_cameras();
            open(&mut w, &[LOW, HIGH]);
            while w.players[0].as_ref().unwrap().pos.distance(end) > 2.0 {
                assert!(w.time() < 60 * 30 && w.players[0].as_ref().unwrap().active(), "{camp} {}", body(&w, 0));
                w.step([crate::roof::forward(&w, 0), Input::IDLE]);
            }
        }
    }

    /// 돌풍 없이는 두 물길이 40초가 지나도 그대로이고, 회오리 없이는 턱을 오르지 못한다.
    #[test]
    fn each_wind_is_needed() {
        for players in [&[0][..], &[1], &[0, 1]] {
            for banned in [Spell::Gust, Spell::Whirl] {
                let mut w = learned(players);
                let first = banned == Spell::Gust;
                w.level.floor_mut().camp = Some(if first { 4 } else { 5 });
                w.step([Input::IDLE; 2]);
                for &i in players {
                    seat(&mut w, i, if first { Vec3::new(30.0, 20.0, -4.0) } else { spot(UPPER, 40.0, 23.7) - AXIS }, if first { Vec3::Z } else { ways(40.0)[0] });
                }
                w.cut_cameras();
                let solo = w.solo();
                for _ in 0..60 * 40 {
                    let inputs = [0, 1].map(|i| {
                        let all = w.bot(i);
                        let own = Spell::of(Element::Wind, i) == banned;
                        Input { spell: all.spell && !own, other: all.other && (own || !solo), ..all }
                    });
                    w.step(inputs);
                    assert!(players.iter().all(|&i| if first { body(&w, i).z < 1.7 } else { body(&w, i).y < 28.0 }), "{players:?} {banned:?}");
                }
                assert!(dry(&w.level, HIGH) == 0.0 && (!first || dry(&w.level, LOW) == 0.0), "{players:?} {banned:?}");
            }
        }
    }

    /// 마당에서는 뛰어도 물받이의 턱이 바퀴를 가리고, 회오리에 떠야 보인다. 첫 바퀴는 물에 밀려 선 어느 자리에서든 맞는다.
    #[test]
    fn the_high_wheel_hides_behind_its_trough() {
        let mut w = learned(&[0]);
        let mut blow = |at: Vec3, group: usize| {
            let p = w.players[0].as_mut().unwrap();
            p.seat(AXIS + at, Vec3::Z);
            p.spell_wait = 0;
            p.held = Input::IDLE;
            w.level.switches.iter_mut().filter(|s| [LOW, HIGH].contains(&s.group)).for_each(|s| s.on_until = 0);
            w.level.gates.iter_mut().for_each(|g| g.t = 0.0);
            w.step([Input { spell: true, ..Input::IDLE }, Input::IDLE]);
            w.level.switches.iter().any(|s| s.group == group && s.on_until > 0)
        };
        for (x, z) in (-19..=-9).flat_map(|x| (-10..=1).map(move |z| (x as f32, z as f32 + 0.5))) {
            for y in 0..=31 {
                assert!(!blow(Vec3::new(x, 30.5 + y as f32 * 0.1, z), HIGH), "{x} {y} {z}");
            }
        }
        for x in [-15.4, -14.0, -12.6] {
            assert!(blow(Vec3::new(x, 35.5, 1.6), HIGH), "{x}");
        }
        for n in 0..=19 {
            let x = 28.1 + n as f32 * 0.2;
            for z in [1.0, 1.1, 1.2] {
                assert!(blow(Vec3::new(x, 20.5 + z * 2.2 / 4.5 + 0.06, z), LOW), "{x} {z}");
            }
        }
    }

    /// 물속에서 달리는 사람은 그 뒤의 막에 닿기 전에 떨지 않고 제자리걸음을 하고, 바람을 불면 바로 걸어 나간다.
    #[test]
    fn a_runner_settles_in_the_torrent() {
        for (_, foot) in TORRENTS {
            for off in [-1.8, 0.0, 1.8] {
                let mut w = learned(&[0]);
                seat(&mut w, 0, foot + Vec3::new(off, 0.0, -4.0), Vec3::Z);
                w.cut_cameras();
                (0..120).for_each(|_| w.step([AHEAD, Input::IDLE]));
                for _ in 0..120 {
                    let was = body(&w, 0);
                    w.step([AHEAD, Input::IDLE]);
                    let now = body(&w, 0);
                    assert!((now - was).length() < 0.03 && (0.9..1.4).contains(&now.z) && w.cameras[0].eye().distance(w.prev_cameras[0].eye()) < 0.05, "{off} {was} {now}");
                }
            }
        }
    }

    /// 물이 쏟아지는 동안에는 달리고 뛰고 떠오르고 짝에게 날려져도 그 뒤로 가지 못한다.
    #[test]
    fn nobody_passes_a_live_torrent() {
        for (group, foot) in TORRENTS {
            for seed in 0..12u32 {
                let luck = |k: u32| ((seed * 37 + k * 101) * 7919 % 1009) as f32 / 1009.0;
                let mut w = learned(&[0, 1]);
                for i in 0..2 {
                    seat(&mut w, i, foot + Vec3::new(luck(i as u32) * 3.6 - 1.8, 0.1, -1.0 - luck(2) * 3.0 * i as f32), Vec3::Z);
                }
                w.cut_cameras();
                for t in 0..700u32 {
                    // 바퀴는 돌지 않은 것으로 친다.
                    w.level.switches.iter_mut().filter(|s| [LOW, HIGH].contains(&s.group)).for_each(|s| (s.on_until, s.pos.y) = (0, -50.0));
                    let beat = |i: u32, k: u32| (t + seed * 7 + i * 13) / k;
                    let inputs = [0u32, 1].map(|i| Input {
                        stick: glam::Vec2::new(((beat(i, 40) + seed) % 5) as f32 * 0.4 - 0.8, 1.0),
                        jump: beat(i, 20) % 3 != 0,
                        spell: beat(i, 9) % 6 == 0,
                        ..Input::IDLE
                    });
                    w.step(inputs);
                    for p in w.players.iter().flatten().filter(|p| p.active()) {
                        let at = p.pos - AXIS - foot;
                        // 옆으로 벗어나 떨어지는 사람은 곧 받는다.
                        assert!(at.z < 1.65 || at.y < 0.0 || p.ground.is_none() && p.stood < AXIS.y + foot.y + 1.2, "{group} {seed} {t} {at}");
                    }
                }
                // 떠 있던 사람은 회오리가 그친 뒤에 본다.
                (0..500).for_each(|_| w.step([Input::IDLE; 2]));
                for i in 0..2 {
                    assert!(w.players[i].as_ref().unwrap().ground.is_some() && body(&w, i).z - foot.z < 1.65, "{group} {seed} {}", body(&w, i));
                }
            }
        }
    }

    /// 아래층에서 회오리에 떠 안쪽 벽으로 곧게나 비스듬히 몸을 던져도, 짝의 돌풍에 실려도 벽 위에 서지 못한다. 서면 거기서 한 번 더 떠올라 첫 바퀴를 건너뛴다.
    #[test]
    fn nobody_flies_over_the_inner_wall() {
        // 118틱째의 돌풍이 가장 높이 올린다. 둑의 바로 위는 길이 갑자기 높아지는 데라 촘촘히 본다.
        for a in (0..20).map(|n| 3.0 + n as f32 * 5.0).chain([59.0, 60.0]) {
            for (lean, r) in [(0.0, LOWER - 1.8), (-10.0, LOWER - 0.5), (6.0, LOWER - 0.5), (10.0, LOWER - 0.5)] {
                for (hop, blown) in [(false, None), (true, None), (true, Some(66)), (true, Some(118))] {
                    let mut w = learned(if blown.is_some() { &[0, 1] } else { &[1] });
                    let y = lanes().map(|(p, _)| p[0]).filter(|p| (p.distance(spot(LOWER, a, p.y))) < 3.5).map(|p| p.y).fold(0.0, f32::max);
                    let inward = -ways(a)[1];
                    seat(&mut w, 1, spot(r, a, y + 0.1) - AXIS, inward);
                    if blown.is_some() {
                        seat(&mut w, 0, spot(LOWER + 1.9, a, y + 0.1) - AXIS, inward);
                    }
                    w.cut_cameras();
                    (0..20).for_each(|_| w.step([Input::IDLE; 2]));
                    w.step([Input::IDLE, Input { spell: true, ..Input::IDLE }]);
                    assert!(w.level.floor.as_ref().unwrap().spells.whirl.is_some(), "{a}");
                    let goal = spot(24.0, a + lean, 0.0) - AXIS;
                    for t in 0..340 {
                        let (at, view) = (body(&w, 1), w.cameras[1]);
                        // 다 떠오른 순간에 안쪽으로 난다.
                        let way = if t < blown.unwrap_or(60) { Vec3::ZERO } else { (goal - at).with_y(0.0).normalize_or_zero() };
                        let stick = glam::Vec2::new(way.dot(view.right()), way.dot(view.heading));
                        w.step([Input { spell: Some(t) == blown, ..Input::IDLE }, Input { stick, jump: hop && t < 20, ..Input::IDLE }]);
                        let p = w.players[1].as_ref().unwrap();
                        assert!(p.ground.is_none() || body(&w, 1).with_y(0.0).length() > 28.0, "{a} {lean} {hop} {blown:?} {}", body(&w, 1));
                        assert!(body(&w, 1).y - RADIUS < rim(a), "{a} {lean} {hop} {blown:?} {}", body(&w, 1));
                    }
                }
            }
        }
    }

    /// 턱 위에 먼저 오른 2P는 짝에게 뛰어내릴 수 있고, 길 밖으로 떨어지면 1초 안에 받는다.
    #[test]
    fn one_may_drop_to_the_partner_but_not_off_the_wall() {
        let mut w = learned(&[0, 1]);
        seat(&mut w, 0, spot(UPPER, 40.0, 23.7) - AXIS, ways(40.0)[0]);
        seat(&mut w, 1, spot(UPPER, 63.0, 28.1) - AXIS, -ways(60.0)[0]);
        w.cut_cameras();
        (0..20).for_each(|_| w.step([Input::IDLE; 2]));
        for _ in 0..150 {
            w.step([Input::IDLE, Input { stick: glam::Vec2::NEG_Y, ..Input::IDLE }]);
            assert!(w.players[1].as_ref().unwrap().active(), "{}", body(&w, 1));
        }
        assert!(body(&w, 1).y < 25.0);

        for ([a, b], wall) in lanes() {
            let right = (b - a).with_y(0.0).normalize().cross(Vec3::Y);
            for side in [1.0, -1.0].into_iter().filter(|side| *side != wall) {
                let mut w = learned(&[0]);
                open(&mut w, &[LOW, HIGH]);
                let foot = a.midpoint(b) - AXIS;
                seat(&mut w, 0, foot + Vec3::Y * 0.05, right);
                (0..10).for_each(|_| w.step([Input::IDLE; 2]));
                let out = foot + right * side * (HALF + 0.9);
                if w.level.ground_below(AXIS + out + Vec3::Y).is_some_and(|g| g.dist < 5.5) {
                    continue;
                }
                w.players[0].as_mut().unwrap().pos = AXIS + out + Vec3::Y * RADIUS;
                let caught = (0..60).position(|_| { w.step([Input::IDLE; 2]); !w.players[0].as_ref().unwrap().active() });
                (0..90).for_each(|_| w.step([Input::IDLE; 2]));
                assert!(caught.is_some() && body(&w, 0).distance(foot) < 1.0, "{foot} {side} {caught:?} {}", body(&w, 0));
            }
        }
    }

    /// 떠서 바퀴를 분 1P는 뒤로 밀려도 마당에 내려선다.
    #[test]
    fn the_recoil_lands_on_stone() {
        for held in [false, true] {
            for x in [-15.0, -14.0, -13.0] {
                let mut w = learned(&[0]);
                seat(&mut w, 0, Vec3::new(x, 30.0, 0.9), Vec3::Z);
                w.cut_cameras();
                w.step([AHEAD, Input::IDLE]);
                w.step([Input { other: true, ..AHEAD }, Input::IDLE]);
                (0..300).find(|_| { w.step([AHEAD, Input::IDLE]); body(&w, 0).y > 35.2 }).unwrap_or_else(|| panic!("{x} {} {:?}", body(&w, 0), w.level.floor.as_ref().unwrap().spells.whirl));
                w.step([GUST, Input::IDLE]);
                (0..100).for_each(|_| w.step([if held { AHEAD } else { Input::IDLE }, Input::IDLE]));
                assert!(w.falls == 0 && w.players[0].as_ref().unwrap().active() && dry(&w.level, HIGH) == 1.0, "{x} {}", body(&w, 0));
                assert!(w.players[0].as_ref().unwrap().ground.is_some(), "{x} {}", body(&w, 0));
            }
        }
    }

    /// 네 원소를 다 배우고 불을 골라 와도 이 층에서는 바람만 쓴다. 배우기 전에는 아무것도 없다.
    #[test]
    fn only_wind_blows_here() {
        let mut w = enter(&[0, 1]);
        assert!([0, 1].iter().all(|&i| w.spell(i).is_none()));
        [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire].into_iter().for_each(|s| w.party.learn(s));
        w.heroes.iter_mut().for_each(|h| h.element = Element::Fire);
        let press = [Input { next: true, ..Input::IDLE }, Input::IDLE, Input { pick: Some(Element::Water), ..Input::IDLE }, Input::IDLE];
        for input in press {
            w.step([input; 2]);
            assert!(w.spell(0) == Some(Spell::Gust) && w.spell(1) == Some(Spell::Whirl));
            assert!(w.heroes.iter().all(|h| h.element == Element::Fire) && !w.notices.iter().any(|n| matches!(n.event, Event::Locked(_))));
        }
    }

    /// 배우는 바퀴를 건드리지 않고 지나쳐도 바람을 배운다.
    #[test]
    fn whoever_passes_the_small_wheel_learns_wind() {
        let mut w = enter(&[0]);
        w.step([Input::IDLE; 2]);
        assert!(!w.party.skills.contains(&Skill::Wind));
        seat(&mut w, 0, Vec3::new(-14.0, 21.3, -36.5), Vec3::Z);
        w.step([Input::IDLE; 2]);
        assert!(w.party.skills.contains(&Skill::Wind));
    }

    /// 이음매에 걸리지 않고, 길의 끝에서 끝까지 틈이 없다. 느리게 걸어도 돌계단 위에서 멈추지 않는다.
    #[test]
    fn the_gutters_have_no_lips_or_holes() {
        let mut w = learned(&[0]);
        for ([a, b], _) in lanes() {
            let right = (b - a).with_y(0.0).normalize().cross(Vec3::Y);
            for (k, off) in (0..=8).flat_map(|k| [0.2 - HALF, 0.0, HALF - 0.2].map(|off| (k, off))) {
                let at = a.lerp(b, k as f32 / 8.0) + right * off;
                let dist = w.level.ground_below(at + Vec3::Y * 0.5).map(|g| g.dist);
                assert!(dist.is_some_and(|d| (d - 0.5).abs() < 0.16), "{} {off} {dist:?}", at - AXIS);
            }
        }
        open(&mut w, &[LOW]);
        seat(&mut w, 0, Vec3::new(30.0, 20.0, -1.0), Vec3::Z);
        w.cut_cameras();
        (0..60 * 6).for_each(|_| w.step([Input { stick: glam::Vec2::Y * 0.4, ..Input::IDLE }, Input::IDLE]));
        assert!(body(&w, 0).y > 22.6, "{}", body(&w, 0));
    }

    /// 비탈 위에서 뛰어올라도 화면이 앞뒤의 다른 토막으로 옮겨 붙어 돌지 않는다.
    #[test]
    fn no_jump_on_the_gutters_turns_the_view() {
        for ([a, b], _) in lanes() {
            let right = (b - a).with_y(0.0).normalize().cross(Vec3::Y);
            for off in [-1.8, 0.0, 1.8] {
                let at = a.midpoint(b) + right * off + Vec3::Y * RADIUS;
                let dir = |up: f32| road(SHOT).dir(at + Vec3::Y * up);
                for up in [1.0, 2.0, 3.2] {
                    let turned = dir(0.0).angle_between(dir(up)).to_degrees();
                    assert!(turned < 40.0, "{} {up} {turned}", at - AXIS);
                }
            }
        }
    }

    /// 첫 화면은 아무것도 뚫지 않고 물러나 놀이의 화면에서 끝난다.
    #[test]
    fn the_opening_glides_through_open_air() {
        let mut w = enter(&[0]);
        w.level.floor_mut().visited[1] = false;
        w.cut_cameras();
        let start = w.tick;
        while w.tick < start + 300 {
            w.step([Input::IDLE; 2]);
            let (new, old) = (w.cameras[0].pose(), w.prev_cameras[0].pose());
            assert!(w.level.blocks.iter().all(|b| b.look == Look::Barrier || b.push_out(new.eye, 0.4).is_none()), "{} {}", w.tick, new.eye - AXIS);
            assert!((new.target - new.eye).angle_between(old.target - old.eye) < 0.08 && new.eye.distance(old.eye) < 0.5, "{} {} {}", w.tick, new.eye - AXIS, old.eye - AXIS);
            assert!(w.revealing() || w.tick > start + 250);
        }
        assert!(w.cameras[0].eye().distance(w.players[0].as_ref().unwrap().pos) < 12.0);
    }

    /// 1P가 먼저 턱 위로 올라가 있어도 2P는 기다리지 않고 혼자 떠올라 따라간다.
    #[test]
    fn the_second_one_follows_a_partner_who_went_ahead() {
        let mut w = learned(&[0, 1]);
        seat(&mut w, 0, Vec3::new(-14.0, 30.0, 0.0), Vec3::Z);
        seat(&mut w, 1, spot(UPPER, 40.0, 23.7) - AXIS, ways(40.0)[0]);
        w.cut_cameras();
        while w.room() == Some(1) {
            assert!(w.time() < 60 * 30, "{} {}", body(&w, 0), body(&w, 1));
            w.step([w.bot(0), w.bot(1)]);
        }
    }

    /// 떠올라 바퀴를 맞히기까지 부는 횟수가 평균 두 번을 넘지 않고, 둘이서 5초를 기다리는 데가 없다.
    #[test]
    fn the_wheel_does_not_take_many_tries() {
        for players in [&[0][..], &[1], &[0, 1]] {
            let (mut gusts, runs) = (0, 24);
            for n in 0..runs {
                let mut w = learned(players);
                for &i in players {
                    seat(&mut w, i, Vec3::new(-15.5 + n as f32 * 0.13, 30.0, -6.0 - i as f32), Vec3::Z);
                }
                w.cut_cameras();
                let start = w.tick;
                while w.room() == Some(1) {
                    assert!(w.tick < start + 60 * 12, "{players:?} {n} {}", body(&w, players[0]));
                    let inputs = [w.bot(0), w.bot(1)];
                    w.step(inputs);
                    gusts += w.notices.iter().filter(|x| x.event == Event::Cast(Spell::Gust) && x.tick == w.tick).count();
                }
            }
            println!("{players:?} 한 번에 {:.2}번", gusts as f32 / runs as f32);
            assert!(gusts <= runs * 2, "{players:?} {gusts}");
        }
    }
}
