//! 수정 온실의 배치: 앞마당과 일곱 방과 반짝의 무대. 방마다 자리는 그 방의 서쪽 끝에서 잰다.
//!
//! 앞마당 → 계단 폭포 → 커튼 회랑 → 네 유리 갱 → 달과 해의 집 → 바닥 밑의 바닥 → 빗물 수로 → 장미 다리 → 앞마당 → 무대

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec2, Vec3};

use super::light;
use super::{ballroom, curtain, falls, glass, rain, rose, moon, well, whale, yard};
use crate::camera::{BEHIND, Shot, View, Way};
use crate::castle::{Blade, Drop, HEDGE, Place};
use crate::level::{Block, EnemyKind, Level, Look};
use crate::rooms::Bot;
use crate::rpg::Skill;
use crate::{Input, World};

/// 앞마당은 무대 바로 서쪽이고, 나머지 방은 가는 차례대로 더 서쪽에 있다.
pub const SPANS: [[f32; 2]; 9] = [
    [-1120.0, -954.0],
    [-912.0, -682.0],
    [-640.0, -500.0],
    [-458.0, -402.0],
    [-360.0, -304.0],
    [-262.0, -112.0],
    [-70.0, -42.0],
    [0.0, 108.0],
    ballroom::SPAN,
];
/// `SPANS`에서 방의 번호.
pub const ROSE: usize = 0;
pub const RAIN: usize = 1;
pub const UNDER: usize = 2;
pub const MOON: usize = 3;
pub const GLASS: usize = 4;
pub const CURTAIN: usize = 5;
pub const FALLS: usize = 6;
pub const YARD: usize = 7;
pub const STAGE: usize = 8;

pub(super) const NARROW: [f32; 2] = [-5.0, 5.0];
/// 장미 다리.
pub const BROAD: [f32; 2] = [-13.0, 13.0];
/// 커튼 회랑의 아래층. 위층은 그 위에 매달린 좁은 다리다.
pub const NAVE: [f32; 2] = [-14.0, 14.0];
/// 계단 폭포의 남북 끝.
const LONG: [f32; 2] = [-78.0, 78.0];

// 스위치의 번호. 같은 색으로 그린다.
pub(super) const WIND: usize = 150;
/// 앞마당의 동쪽과 무대로 가는 문.
pub(super) const CROWN: usize = 153;
pub(super) const DASH: usize = 20;
pub(super) const HOOK: usize = 21;
/// 새싹의 방, 자리, 다 자란 높이.
const BUDS: [(usize, Vec3, f32); 6] = [
    (YARD, Vec3::new(17.0, 0.4, 0.0), 5.0),
    (FALLS, Vec3::new(9.0, 0.4, 67.0), 3.2),
    (CURTAIN, Vec3::new(80.5, 12.4, 0.0), 17.0),
    (ROSE, rose::BUDS[0], 5.0),
    (ROSE, rose::BUDS[1], 12.2),
    (ROSE, rose::BUDS[2], 19.4),
];
/// 공을 타고 달릴 때. 넓은 렌즈가 빠르게 느끼게 하고, 조금 높아 앞의 구멍과 톱니가 보인다.
pub(super) const RACE: Shot = Shot { up: 5.2, lens: 70.0, ..BEHIND };
/// 방의 서쪽 끝에서 잰 자리.
pub fn at(room: usize, x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(SPANS[room][0] + x, y, z)
}

pub(super) fn along(room: usize, [west, east]: [f32; 2]) -> [f32; 2] {
    [SPANS[room][0] + west, SPANS[room][0] + east]
}

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Crystal, &SPANS, ballroom::EXIT);
    yard::build(&mut l);
    falls(&mut l);
    curtain::build(&mut l);
    glass::build(&mut l);
    moon::build(&mut l);
    well::build(&mut l);
    rain::build(&mut l);
    rose::build(&mut l);
    // 구역이 없어 보스를 비추는 화면을 쓴다.
    ballroom::build(&mut l, STAGE);
    for (room, low, high) in BUDS {
        l.sprout(at(room, low.x, low.y, low.z), high, Vec2::splat(3.2));
    }

    let (east, west, south) = (Vec3::X, Vec3::NEG_X, Vec3::Z);
    for (from, to, group) in [
        ((yard::DOOR, south), (at(FALLS, 14.0, 30.0, -76.6), south), Some(yard::EYE)),
        ((at(FALLS, 26.6, 0.0, 70.0), west), (at(CURTAIN, 3.0, 0.0, 0.0), east), None),
        ((at(CURTAIN, 8.0, 12.0, -1.6), south), (at(GLASS, 3.0, 0.0, 0.0), east), None),
        ((at(GLASS, 28.0, 36.0, -1.6), south), (moon::DOORS[0], east), None),
        ((moon::DOORS[1], west), (at(UNDER, 5.0, well::TOP, -1.6), south), Some(moon::KEY)),
        ((at(UNDER, 135.5, 0.0, -1.6), south), (at(RAIN, 7.5, rain::TOP, -5.6), south), None),
        ((at(RAIN, 227.0, 0.0, 0.0), west), (at(ROSE, 5.0, 0.0, -5.6), south), None),
        ((at(ROSE, 163.0, rose::TOPS[2], 0.0), west), (at(YARD, 94.0, 12.0, -6.6), south), Some(rose::EYE)),
        ((at(YARD, 104.0, 0.0, -6.6), south), (ballroom::door(), south), Some(CROWN)),
    ] {
        l.passage([from, to], None, group);
    }
    l
}

pub(super) const fn chase(dir: Vec3, shot: Shot) -> View {
    View::Chase { way: Way::Line(dir), shot }
}

/// 바닥부터 `top`까지 메운 화단. 떨어진 사람이 속으로 들어가지 않게 얹지 않고 채운다.
fn bed(l: &mut Level, [west, east]: [f32; 2], [north, south]: [f32; 2], top: f32) {
    l.blocks.push(Block {
        center: Vec3::new((west + east) / 2.0, top / 2.0 - 1.0, (north + south) / 2.0),
        half: Vec3::new((south - north) / 2.0, top / 2.0 + 1.0, (east - west) / 2.0),
        rot: Quat::from_rotation_y(-FRAC_PI_2),
        look: Look::Floor,
    });
}

/// 남북을 모두 막는 수정 커튼과, 깨진 뒤에도 남아 넘어가지 못하게 하는 위쪽. 넓으면 부딪힌 폭만 깨진다.
pub(super) fn drape(l: &mut Level, x: f32, [north, south]: [f32; 2], [low, high, sky]: [f32; 3]) {
    let folds = ((south - north) / 10.0).ceil();
    let wide = (south - north) / folds / 2.0;
    for n in 0..folds as u32 {
        l.blocks.push(Block {
            center: Vec3::new(x, (low + high) / 2.0, north + wide * (n as f32 * 2.0 + 1.0)),
            half: Vec3::new(wide, (high - low) / 2.0, 0.5),
            rot: Quat::from_rotation_y(FRAC_PI_2),
            look: Look::Crystal,
        });
    }
    l.wall(Vec3::new(x - 0.4, high, north), Vec3::new(x + 0.4, sky, south), Look::Unseen);
}

pub(super) fn coins(l: &mut Level, from: Vec3, step: Vec3, count: u32) {
    l.floor_mut().coins.extend((0..count).map(|i| from + step * i as f32));
}

pub(super) fn blade(l: &mut Level, from: Vec3, to: Vec3, period: u32, phase: f32, radius: f32) {
    l.floor_mut().blades.push(Blade { from, to, period, phase, radius, lamp: None, frost: Default::default() });
}

pub(super) fn stone(l: &mut Level, top: Vec3, floor: f32, late: u32) {
    l.floor_mut().drops.push(Drop { top, floor, period: 240, late, lamp: false, when: None, on: false, frost: Default::default() });
}

/// 방의 크기를 재는 바탕. 돌을 쌓은 단의 밑에 얇게 깔린다.
pub(super) fn base(l: &mut Level, room: usize, [north, south]: [f32; 2], y: f32) {
    let [west, east] = SPANS[room];
    l.blocks.push(Block { center: Vec3::new((west + east) / 2.0, y - 0.1, (north + south) / 2.0), half: Vec3::new((south - north) / 2.0, 0.1, (east - west) / 2.0), rot: Quat::from_rotation_y(-FRAC_PI_2), look: Look::Floor });
}

/// 부채꼴 단. `center`는 윗면에 있는 축이고, 각은 동쪽이 0, 북쪽이 90도다.
pub(super) fn fan(l: &mut Level, center: Vec3, [near, far]: [f32; 2], [from, to]: [f32; 2], count: u32, thick: f32) {
    let step = (to - from).to_radians() / count as f32;
    for n in 0..count {
        let rot = Quat::from_rotation_y(from.to_radians() + step * (n as f32 + 0.5));
        let half = Vec3::new((far - near) / 2.0, thick / 2.0, far * (step / 2.0).tan());
        l.blocks.push(Block { center: center + rot * Vec3::X * (near + far) / 2.0 - Vec3::Y * thick / 2.0, half, rot, look: Look::Stage });
    }
}

/// 계단 폭포. 북쪽 꼭대기에서 화면 쪽으로 30m를 내려온다. 골짜기와 폭포와 연잎은 제 파일에 있다.
fn falls(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(FALLS, x, y, z);
    let span = SPANS[FALLS];
    l.fence(span, LONG, [38.0, 38.0, 42.0, HEDGE]);
    l.ground(span, [60.0, 78.0]);
    // 들어오는 문의 문턱. 첫 단에 덮이지만, 방이 어디서 시작하는지는 바닥으로 잰다.
    bed(l, span, [-78.0, -75.5], 29.9);
    bed(l, span, [falls::GATES[1].1 - 0.5, 20.0], 16.0);
    falls::build(l);
    l.add_enemy(EnemyKind::Chaser, v(20.0, 0.6, 66.0), Vec3::Z);
    // 물미끄럼: 달리면 저절로 빨라진다.
    let (drop, run) = (16.0f32, 40.0f32);
    let lean = Quat::from_rotation_x((drop / run).atan());
    l.blocks.push(Block { center: v(14.0, drop / 2.0, 40.0) - lean * Vec3::Y, half: Vec3::new(14.0, 1.0, drop.hypot(run) / 2.0), rot: lean, look: Look::Slope });
    let slope = falls::slope;
    for (z, phase) in [(36.5, 0.0), (47.0, 0.5)] {
        blade(l, v(4.0, slope(z) + 0.9, z), v(24.0, slope(z) + 0.9, z), 260, phase, 1.1);
    }
    for (x, z) in [(6.0, 24.0), (22.0, 38.0), (6.0, 50.0)] {
        coins(l, v(x, slope(z) + 1.0, z), Vec3::new(0.8, -1.0, 2.5), 3);
    }
    // 수련 연못: 자란 새싹에서만 닿는 선반
    l.wall(v(0.0, 6.5, 63.5), v(2.6, 7.0, 70.5), Look::Prop);
    coins(l, v(1.2, 7.8, 64.8), Vec3::Z * 1.5, 4);
    for (x, y, z, big) in [(24.0, 27.8, -48.0, false), (6.5, 20.8, -9.5, false), (24.0, 16.8, 17.5, false), (23.0, 0.8, 75.0, true)] {
        l.add_fruit(v(x, y, z), big);
    }
    l.floor_mut().camps.extend([v(11.0, 30.0, -74.6), v(14.0, 27.0, -49.5), v(12.0, falls::DECK, -44.0), v(11.5, 20.0, -11.0), v(12.0, 16.0, 17.0), v(14.0, 0.0, 65.0)]);
    l.lower(v(14.0, 31.0, LONG[0] - 0.5), 30.8);
    // 다 내려오면 폭포를 돌아본다. 문이 있는 쪽으로 조금 튼다.
    l.zone(v(-1.0, -20.0, 63.0), v(29.0, 12.0, 79.0), View::far(Vec3::new(0.34, 0.0, -0.94).normalize(), 16.0, 5.5, 4.0));
    // 물미끄럼은 바닥이 기운 만큼 높이 떠서 끝까지 내려다본다.
    l.shot(v(-1.0, -20.0, 15.4), v(29.0, 60.0, 63.0), chase(Vec3::Z, Shot { back: 8.0, up: 6.2, aim: -2.4, ..RACE }));
}

/// 부서진 끝. 가운데 `clear`만큼은 곧게 두고, 그 밖은 `way` 쪽으로 물결치듯 들쭉날쭉 내민다.
pub(super) fn ragged(l: &mut Level, x: f32, way: f32, [north, south]: [f32; 2], clear: f32, [low, top]: [f32; 2]) {
    let count = ((south - north) / 2.1).round() as u32;
    let wide = (south - north) / count as f32;
    for n in 0..count {
        let z = north + wide * (n as f32 + 0.5);
        if z.abs() < clear + wide / 2.0 {
            continue;
        }
        let far = 0.9 + 0.6 * (z * 0.55 + x).sin() + 0.3 * (z * 2.3 + x * 1.7).sin();
        let ends = [x - way * 0.4, x + way * far];
        l.wall(Vec3::new(ends[0].min(ends[1]), low, z - wide / 2.0), Vec3::new(ends[0].max(ends[1]), top, z + wide / 2.0), Look::Stage);
    }
}

/// 온실을 끝까지 푸는 자동 입력. 자리와 높이만 보고 정하므로 어느 이정표에서 시작해도 된다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    // 문은 둘을 함께 옮긴다. 온 길로 되돌아가지는 않는다.
    let way_on = floor.passage(p.pos).is_some_and(|(n, side)| side == 0 && w.passable(&floor.passages[n]));
    if way_on && p.ground.is_some() {
        return Input { special: !p.held.special, ..Default::default() };
    }
    let b = Bot::new(w, i, p);
    let room = floor.room(p.pos);
    let x = p.pos.x - floor.span(room)[0];
    match room {
        YARD => to_stage(&b, x),
        FALLS => down_falls(&b),
        CURTAIN => curtain::bot(&b, x),
        GLASS => glass::bot(&b),
        MOON => moon::bot(&b),
        UNDER => if x < well::EAST && b.feet().y > 1.0 { well::bot(&b, x) } else { on_whale(&b, x) },
        RAIN => rain::bot(&b, x),
        ROSE => rose::bot(&b, x),
        _ => b.walk(Vec3::new(ballroom::EXIT + 1.0, 0.0, b.lane)),
    }
}

/// `goal`로 간다. 모자라면 한 번 더 뛰고, 앞을 막은 수정은 대시로 깬다.
pub(super) fn reach(b: &Bot, goal: Vec3) -> Input {
    let (level, p) = (&b.w.level, b.p);
    let way = (goal - p.pos).with_y(0.0);
    let mut input = b.go(goal.x, goal.y, goal.z);
    if p.ground.is_none() {
        let low = goal.y > p.stood + 0.6 && b.feet().y < goal.y + 0.4 && way.length() > 1.0;
        let pit = goal.y > b.feet().y - 3.0 && level.ground_below(p.pos).is_none_or(|g| g.dist > 3.5);
        input.jump = p.vel.y > 0.0 || (low || pit) && !p.held.jump;
    }
    let ahead = |far: f32| p.pos + way.normalize_or_zero() * far;
    let shut = level.blocks.iter().any(|c| c.look == Look::Crystal && c.half.y > 1.0 && [0.6, 1.4, 2.2].into_iter().any(|far| c.overlap(ahead(far), 0.6).is_some()));
    input.dash = shut && b.w.can(Skill::Dash) && !p.held.dash && p.vel.dot(way) > -0.5;
    input
}

/// 새싹에 올라타 발밑에 방울을 불고, 다 자라면 `to`로 건너간다.
pub(super) fn ride(b: &Bot, bud: usize, to: Vec3) -> Input {
    let (w, p) = (b.w, b.p);
    let (_, low, high) = BUDS[bud];
    let block = &w.level.blocks[w.level.floor.as_ref().expect("층 안이다").sprouts[bud].block];
    let top = block.center + Vec3::Y * block.half.y;
    let feet = b.feet().y;
    let flat = (top - p.pos).with_y(0.0);
    let on = flat.abs().max_element() < 1.7 && (feet - top.y).abs() < 0.3;
    // 모서리에 걸쳐 멈췄으면 내려와서 다시 탄다.
    let hung = p.ground.is_none() && p.vel.length() < 0.5;
    if on && top.y < high - 0.1 {
        // 바로 앞을 보고 불어야 발밑의 새싹에 닿는다.
        Input { attack: true, ..Default::default() }
    } else if on || p.ground.is_none() && !hung && p.stood > high - 0.5 {
        reach(b, to)
    } else if top.y > feet + 5.0 {
        // 혼자 자라 버렸으면 다시 움츠러들 때까지 밑에서 기다린다.
        b.walk(low.with_x(top.x - 2.8))
    } else {
        reach(b, top)
    }
}

/// 가는 쪽을 보고 서서 쏜다.
pub(super) fn shoot(b: &Bot, stand: Vec3, way: Vec3) -> Input {
    let p = b.p;
    if (p.pos - stand).with_y(0.0).length() > 1.0 {
        return reach(b, stand);
    }
    let turned = p.facing.dot(way) > 0.95;
    Input { attack: turned, ..b.walk(p.pos + way * if turned { 0.0 } else { 0.5 }) }
}

fn to_stage(b: &Bot, x: f32) -> Input {
    let v = Vec3::new;
    let y = b.feet().y;
    match x {
        68.0.. if !b.on(CROWN) => yard::ring(b),
        68.0.. if y > 11.0 => b.go(75.0, 0.0, 1.0),
        68.0.. => reach(b, v(104.0, 0.0, -5.0)),
        ..15.2 if y < 3.0 => yard::road(b),
        ..20.2 if y < 7.0 => ride(b, 0, v(22.0, 7.2, 0.0)),
        44.0.. if y < 1.0 && !b.on(yard::EYE) => yard::bot(b),
        _ => reach(b, v(60.0, 0.0, -5.4 + b.lane * 0.4)),
    }
}

fn down_falls(b: &Bot) -> Input {
    if let Some(input) = falls::bot(b) {
        return input;
    }
    let z = b.p.pos.z;
    let v = |z: f32| at(FALLS, 14.0 + b.lane, 0.0, z);
    if z < 60.5 { reach(b, v(z + 9.0)) } else { reach(b, at(FALLS, 25.4, 0.0, 70.0)) }
}

/// 고래를 기다려 타고, 문 앞에서 거울로 두 눈을 깨우고, 톱니를 뛰어넘는다.
fn on_whale(b: &Bot, x: f32) -> Input {
    let p = b.p;
    let whale = b.w.level.floor.as_ref().expect("층 안이다").whale.expect("호수의 고래다");
    if x > whale::LEDGE - 0.5 || whale.done() {
        return reach(b, at(UNDER, 135.5, 0.0, 0.0));
    }
    if !whale.bears(p.pos) {
        // 고래가 나루에 닿아 있을 때만 건너탄다.
        let home = whale.along() < whale::FROM + 0.5;
        return if home || p.ground.is_none() { reach(b, whale.pos) } else { b.walk(at(UNDER, 11.0, whale::LOW, b.lane)) };
    }
    let sharp = b.w.level.floor.iter().flat_map(|f| f.sharp(b.w.tick + 14)).any(|(at, _)| {
        let to = at - p.pos;
        (0.0..5.0).contains(&to.x) && to.z.abs() < 3.0 && to.y.abs() < 2.0
    });
    // 저마다 제 쪽 거울을 맡는다. 혼자면 차례로 둘 다 한다.
    let asleep = |e: &&(usize, Vec3)| b.w.level.switches.iter().any(|s| s.pos.distance(e.1) < 0.1 && s.on_until != u32::MAX) && (e.1.x - whale.pos.x).abs() < 14.0;
    let lamps = light::of(b.w, UNDER).1.iter().enumerate().filter(|(n, _)| b.w.solo() || *n == b.i);
    if let Some((lamp, eye)) = lamps.filter_map(|(_, l)| Some((l, l.eyes.iter().find(asleep)?.1))).next() {
        let near = (p.pos - lamp.foot).with_y(0.0).length() < 1.9;
        return if sharp && whale.speed > 1.0 { Input { jump: b.hop(true), ..Input::default() } } else if near { falls::swing(b, lamp, eye) } else { b.walk(lamp.foot - Vec3::X * 1.4) };
    }
    Input { jump: b.hop(sharp), ..b.walk(whale.pos + Vec3::new(-1.0, 0.0, b.lane)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::walk;
    use crate::rpg::{FLAME, GUST};
    use crate::{DT, RADIUS, State};
    use std::f32::consts::TAU;

    const IDLE: Input = Input::IDLE;
    const NAMES: [&str; 9] = ["장미 다리", "빗물 수로", "바닥 밑의 바닥", "달과 해의 집", "네 유리 갱", "커튼 회랑", "계단 폭포", "앞마당", "무대"];

    /// 빛으로만 여는 눈: 방, 그 앞의 이정표, 눈의 번호, 넘지 못할 x
    const LOCKS: [(usize, Vec3, usize, f32); 8] = [(CURTAIN, Vec3::new(105.5, 0.0, 2.0), curtain::LAST, 131.2), (YARD, Vec3::new(55.0, 0.0, -3.0), yard::EYE, 68.0), (CURTAIN, Vec3::new(6.5, 0.0, 2.0), curtain::EYE, 40.6), (GLASS, Vec3::new(6.0, 0.0, 2.0), glass::LIDS[0][0], 60.0), (GLASS, Vec3::new(6.0, 0.0, 2.0), glass::LIDS[1][0], 60.0), (ROSE, Vec3::new(106.4, rose::TOPS[0], -1.2), rose::EYE, 170.0), (UNDER, Vec3::new(11.0, whale::LOW, 2.0), whale::GATES[0].1, 52.0), (UNDER, Vec3::new(11.0, whale::LOW, 2.0), whale::GATES[1].1, 84.0)];
    /// 돌을 `mason.py`로 쌓는 방과, 모형 하나의 가장 긴 길이
    const PART: f32 = 57.0;
    const ROOMS: [(&str, usize); 7] = [("Yard", YARD), ("Curtain", CURTAIN), ("Glass", GLASS), ("Moon", MOON), ("Rose", ROSE), ("Under", UNDER), ("Rain", RAIN)];

    fn greenhouse(players: &[usize]) -> World {
        let mut w = World::new(level());
        players.iter().for_each(|&i| w.join(i));
        w
    }

    /// `camp`에서 다시 시작한다. 거기까지 오는 동안 켰을 것은 켜 둔다.
    fn from_camp(players: &[usize], camp: usize) -> World {
        let mut w = World::new(level());
        let floor = w.level.floor_mut();
        floor.camp = Some(camp);
        let spot = floor.camps[camp];
        let room = floor.room(spot);
        let done = room < CURTAIN || room == CURTAIN && camp != 10 || room == YARD && spot.x > 68.0 || room == STAGE;
        let on = |g: usize| done && [DASH, HOOK].contains(&g) || room == YARD && spot.y < 1.0 && spot.x > 68.0 && g == CROWN;
        w.level.switches.iter_mut().filter(|s| on(s.group)).for_each(|s| s.on_until = u32::MAX);
        if done {
            w.party.learn(Skill::Dash);
        }
        players.iter().for_each(|&i| w.join(i));
        w
    }

    fn spots(w: &World) -> Vec<Vec3> {
        let floor = w.level.floor.as_ref().unwrap();
        w.players.iter().flatten().map(|p| p.pos - Vec3::X * floor.span(floor.room(p.pos))[0]).collect()
    }

    /// 돌을 다듬는 `mason.py`는 이 목록의 상자마다 돌을 쌓는다. 배치를 바꾸면 `STONES=1`로 이 시험을 돌려 목록을 새로 적고 모형을 다시 만든다.
    #[test]
    fn the_masonry_follows_the_layout() {
        use std::fmt::Write;
        let mut l = level();
        let floor = l.floor_mut().clone();
        let mut text = String::from("{");
        for (name, room) in ROOMS {
            let [west, east] = SPANS[room];
            // 스스로 움직이는 것과, 등과 거울의 받침은 제 모형이 있다.
            let moves = |n: usize| l.gates.iter().any(|g| g.block == n) || floor.sets.iter().any(|s| s.blocks.iter().any(|b| b.0 == n)) || floor.movers.iter().any(|m| m.block == n);
            // 갱에 기울어 낀 색유리도 그렇다.
            let glass = |b: &Block| room == UNDER && b.rot != Quat::IDENTITY;
            let post = |b: &Block| (b.half.x - b.half.z).abs() < 0.01 && b.half.x < 0.6;
            let made = l.blocks.iter().enumerate().filter(|(n, b)| b.look == Look::Stage && (west..east).contains(&b.center.x) && !post(b) && !glass(b) && !moves(*n));
            // 모형 하나가 너무 길지 않게 방을 나누고, 그 금을 넘는 곧은 상자도 금에서 나눈다.
            let count = ((east - west) / PART).ceil();
            let mut rows = vec![];
            for (_, b) in made {
                let mut cuts = vec![b.center.x - b.half.x];
                if b.rot == Quat::IDENTITY {
                    cuts.extend((1..count as u32).map(|n| west + (east - west) * n as f32 / count).filter(|x| (x - b.center.x).abs() < b.half.x - 0.05));
                }
                cuts.push(b.center.x + b.half.x);
                for cut in cuts.windows(2) {
                    let c = b.center.with_x((cut[0] + cut[1]) / 2.0 - (west + east) / 2.0);
                    rows.push(format!("[{:.3},{:.3},{:.3}, {:.3},{:.3},{:.3}, {:.4},{:.4},{:.4},{:.4}]", c.x, c.y, c.z, (cut[1] - cut[0]) / 2.0, b.half.y, b.half.z, b.rot.x, b.rot.y, b.rot.z, b.rot.w));
                }
            }
            write!(text, "{}\n\"{name}\": {{\"long\": {}, \"parts\": {count}, \"boxes\": [\n{}]}}", if text.len() > 1 { "," } else { "" }, east - west, rows.join(",\n")).unwrap();
        }
        text += "\n}\n";
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../game/assets/dressing/mason.json");
        if std::env::var("STONES").is_ok() {
            std::fs::write(path, &text).unwrap();
        }
        assert!(std::fs::read_to_string(path).is_ok_and(|old| old == text), "배치와 돌의 목록이 다르다. STONES=1로 다시 적고 mason.py를 돌린다");
    }

    /// 문간이든 못가든 다리의 옆이든, 걸어 나가거나 날아서 물에 닿은 사람은 떠난 자리로 돌아온다. 물 밑의 바닥에서는 나올 길이 없다.
    #[test]
    fn whoever_walks_or_glides_off_the_side_comes_back() {
        let tops = rose::DRUMS.into_iter().chain([rose::PORCH, rose::HEAD, rose::TOWER]).map(|t| (ROSE, t.0)).chain([rain::PORCH, rain::CISTERN, rain::POOL].map(|t| (RAIN, t.0))).chain([(RAIN, rain::course(120.0)), (RAIN, rain::course(190.0))]);
        for ((room, from), side, i, glides) in tops.flat_map(|t| [-1.0f32, 1.0].into_iter().flat_map(move |s| [(0, false), (1, false), (1, true)].map(move |(i, g)| (t, s, i, g)))) {
            // 탑의 북쪽에는 담이 남아 떨어질 데가 없다.
            if from == rose::TOWER.0 && side < 0.0 { continue }
            let mut w = greenhouse(&[i]);
            w.story = false;
            w.drain = false;
            w.level.enemies.clear();
            w.players[i].as_mut().unwrap().seat(at(room, from.x, from.y, from.z) + Vec3::Y * RADIUS, Vec3::X);
            (0..30).for_each(|_| w.step([IDLE; 2]));
            let mut left = false;
            for t in 0..900 {
                let p = w.players[i].as_ref().unwrap();
                left |= !p.active();
                let walk = Bot::new(&w, i, p).walk(p.pos + Vec3::Z * side * 4.0);
                w.step([if left { IDLE } else { Input { jump: t % 60 < 20, special: glides && t % 60 > 24, ..walk } }; 2]);
            }
            let p = w.players[i].as_ref().unwrap();
            assert!(left && p.active() && p.ground.is_some() && p.pos.y > from.y - 1.0, "{} {i} {glides} {side} {from} {:?} {:?}", NAMES[room], spots(&w), p.state);
        }
    }

    /// 시든 꽃잎에 남아도 걸어 나가면 바람 그물이 다리로 되돌린다.
    #[test]
    fn wilted_petals_never_trap_anyone() {
        for i in 0..2 {
            for side in [1.0, -1.0] {
                let mut w = greenhouse(&[i]);
                w.drain = false;
                w.level.enemies.clear();
                let seat = at(ROSE, rose::START - 5.6, rose::TOPS[0], 0.0);
                w.players[i].as_mut().unwrap().seat(seat + Vec3::Y * RADIUS, Vec3::X);
                // 핀 꽃잎까지 가서 질 때까지 서 있다가, 옆으로 걸어 나간다.
                let mut low = f32::MAX;
                let up = (0..1200).any(|t| {
                    let p = w.players[i].as_ref().unwrap();
                    let to = match t {
                        0..60 => p.pos,
                        60..500 => at(ROSE, rose::START + rose::PETAL / 2.0, rose::TOPS[0], 0.0),
                        _ => p.pos.with_z(side * 9.0),
                    };
                    let input = Bot::new(&w, i, p).walk(to);
                    w.step([input; 2]);
                    let p = w.players[i].as_ref().unwrap();
                    low = low.min(p.pos.y);
                    low < rose::TOPS[0] - 3.0 && p.ground.is_some() && p.pos.y > rose::TOPS[0]
                });
                assert!(up, "{i} {side} {}", w.players[i].as_ref().unwrap().pos);
            }
        }
    }

    /// 방마다 혼자서도 둘이서도 끝내고, 혼자서 5초 넘게 서서 기다리지 않는다. 둘이면 뒤따라오는 짝을 조금 더 기다린다. 화면도 사람을 놓치지 않는다.
    #[test]
    fn every_room_is_crossed_without_waiting() {
        // 들어오는 문에서 가장 가까운 이정표
        let first = |room: usize| {
            let mut l = level();
            let floor = l.floor_mut();
            let door = floor.passages.iter().map(|d| d.ends[1].0).find(|e| room != YARD && floor.room(*e) == room).unwrap_or(Vec3::ZERO);
            (0..floor.camps.len()).min_by(|&a, &b| floor.camps[a].distance(door).total_cmp(&floor.camps[b].distance(door))).unwrap()
        };
        let only = std::env::var("ROOM").ok().and_then(|r| r.parse::<usize>().ok());
        for (room, players) in [YARD, CURTAIN, GLASS, MOON, UNDER, RAIN, ROSE].into_iter().filter(|r| only.is_none_or(|o| o == *r)).flat_map(|r| [&[0][..], &[1], &[0, 1]].map(|p| (r, p))) {
            let mut w = from_camp(players, first(room));
            let (mut still, mut most, mut hidden, mut all) = ([0; 2], 0, 0, 0);
            while w.room() == Some(room) {
                w.step([w.bot(0), w.bot(1)]);
                if std::env::var("SEE").is_ok() && w.tick % std::env::var("SEE").unwrap().parse().unwrap_or(60) == 0 {
                    println!("{} {:?} {:?}", w.tick, spots(&w), light::of(&w, room).1.iter().map(|l| (l.angle.to_degrees() as i32, l.lit, l.ice.is_some())).collect::<Vec<_>>());
                }
                assert!(w.time() < 150 * 60, "{players:?} {} {:?}", NAMES[room], spots(&w));
                for &i in players.iter().filter(|_| !w.paused()) {
                    let Some(p) = w.players[i].as_ref().filter(|p| p.active()) else { continue };
                    still[i] = if p.held.special || p.pos.distance(p.prev_pos) > 0.02 { 0 } else { still[i] + 1 };
                    most = most.max(still[i]);
                    let c = &w.cameras[i];
                    let sees = crate::camera::report::sees([c.eye(), c.target()], c.pose().lens, if w.solo() || w.one_screen { 16.0 / 9.0 } else { 637.0 / 720.0 }, p.pos);
                    if !sees && std::env::var("SEE").is_ok() { println!("밖 {} {i} {:?} 눈 {}", w.tick, spots(&w), c.eye() - Vec3::X * SPANS[room][0]); }
                    (all, hidden) = (all + 1, hidden + u32::from(!sees));
                }
            }
            println!("{} {players:?} {:.1}초, 가장 길게 선 틱 {most}, 화면 밖 {hidden}/{all}, 떨어짐 {}", NAMES[room], w.time() as f32 / 60.0, w.falls);
            let wait = if players.len() == 1 { 300 } else { 360 };
            assert!(most < wait && hidden * 50 <= all, "{players:?} {} {most} {hidden}/{all}", NAMES[room]);
        }
    }

    /// 들어설 때와 빛이 쏟아질 때와 물미끄럼의 끝에서, 놀이를 멈추지 않고 한 번씩 비춘다. 차분한 화면에서는 비추지 않는다.
    #[test]
    fn each_live_shot_is_shown_once_and_never_when_calm() {
        for (room, shots) in [(YARD, vec![2]), (FALLS, vec![3, 4]), (CURTAIN, vec![0, 1]), (GLASS, vec![5, 6, 13, 14]), (UNDER, vec![9, 10, 11]), (RAIN, vec![8]), (ROSE, vec![7, 12])] {
            for (who, calm) in [&[0][..], &[1], &[0, 1]].into_iter().flat_map(|p| [(p, false), (p, true)]) {
                let mut w = greenhouse(&[]);
                w.calm = calm;
                if room < CURTAIN { w.party.learn(Skill::Dash) }
                let floor = w.level.floor_mut();
                let camp = floor.camps.iter().position(|c| room != YARD && floor.room(*c) == room);
                w.level.floor_mut().camp = camp;
                who.iter().for_each(|&i| w.join(i));
                // 비춘 화면마다 이어진 틱. 켜자마자 꺼지면 화면이 튄다.
                let (mut held, mut before) = (vec![], 0);
                while w.room() == Some(room) && w.tick < 60 * 90 {
                    w.step([w.bot(0), w.bot(1)]);
                    let now = w.level.floor_mut().crystal.shown.iter().filter(|s| **s).count();
                    if now > before { held.push(0) }
                    before = now;
                    if let Some(ticks) = held.last_mut().filter(|_| w.reveal.is_some()) { *ticks += 1 }
                }
                let shown: Vec<usize> = (0..15).filter(|&n| w.level.floor_mut().crystal.shown[n]).collect();
                println!("{} {who:?} {calm} {shown:?} {held:?}", NAMES[room]);
                assert!(held.iter().all(|t| *t >= 40), "{who:?} {held:?}");
                // 둘이면 저마다 다른 데를 보고 있을 때는 비추지 않는다.
                assert!(shown.iter().all(|n| shots.contains(n)) && if calm { shown.is_empty() } else { who.len() == 2 || shown == shots }, "{who:?} {calm} {shown:?}");
            }
        }
    }

    /// 배울 수 있는 것을 모두 배우고 거울만 빼고 휘저어도 눈은 뜨지 않고, 눈이 막은 데를 넘지 못한다.
    #[test]
    fn nothing_but_the_light_opens_what_an_eye_guards() {
        use crate::rpg::Element::{Earth, Fire, Water, Wind};
        for (i, seed, (room, camp, eye, limit)) in (0..2).flat_map(|i| (0..16u32).flat_map(move |s| LOCKS.map(|l| (i, s, l)))) {
            let mut w = from_camp(&[i], greenhouse(&[]).level.floor_mut().camps.iter().position(|c| c.distance(at(room, camp.x, camp.y, camp.z)) < 0.1).unwrap());
            w.level.enemies.clear();
            // 고래의 둘째 문은 첫째 문을 열어 두고 시험한다.
            w.level.switches.iter_mut().filter(|s| eye == whale::GATES[1].1 && s.group == whale::GATES[0].1).for_each(|s| s.on_until = u32::MAX);
            w.party.skills = [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound].into();
            w.party.wares.push(crate::rpg::Ware::Boots);
            let mut dice = seed * 7919 + i as u32 * 31 + room as u32 * 977 + 1;
            let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
            let mut input = IDLE;
            for t in 0..60 * 40 {
                let p = w.players[i].as_ref().unwrap();
                if t % 14 == 0 {
                    // 막힌 쪽으로 더 자주 간다.
                    let to = p.pos + Vec3::new(roll(9) as f32 - if limit > camp.x { 2.5 } else { 5.5 }, 0.0, roll(9) as f32 - 4.0);
                    input = Input { jump: roll(3) > 0, dash: roll(4) == 0, special: roll(3) == 0, spell: roll(4) == 0, other: roll(4) == 0, attack: roll(4) == 0, roll: roll(9) == 0, pick: Some([Wind, Earth, Water, Fire][roll(4) as usize]), swift: true, ..Bot::new(&w, i, p).walk(to) };
                }
                let near = light::of(&w, room).1.iter().any(|l| light::within(l, p.pos));
                w.step([Input { special: input.special && !near, ..input }; 2]);
                if w.room() != Some(room) {
                    // 온 문으로 되돌아 나간 것은 막지 않는다.
                    break;
                }
                let x = spots(&w)[0].x;
                assert!(!w.level.group_on(eye, w.tick) && if limit > camp.x { x < limit } else { x > limit }, "{} {i} {seed} {:?}", NAMES[room], spots(&w));
            }
        }
    }

    /// 두 분 안에 다음 방에 들어서거나 층을 끝내는지.
    fn next_room(w: &mut World) -> bool {
        let start = w.room();
        (0..240 * 60).any(|_| {
            w.step([w.bot(0), w.bot(1)]);
            if std::env::var("SEE").is_ok() && w.tick % 120 == 0 { println!("{} {:?} {:?}", w.tick, spots(w), light::of(w, start.unwrap()).1.iter().map(|l| (l.angle, l.lit)).collect::<Vec<_>>()); }
            w.room() != start || w.finished.is_some()
        })
    }

    /// 끝까지 가며 방마다 걸린 초와, 한 사람이 걸은 거리를 적는다.
    fn tour(w: &mut World, limit: u32) -> f32 {
        let (mut walked, mut spent, mut falls) = ([0.0f32; 9], [0.0f32; 9], [0; 9]);
        while w.finished.is_none() {
            let room = w.room().unwrap();
            let state = || w.players.iter().flatten().map(|p| (p.state, p.vel)).collect::<Vec<_>>();
            assert!(w.tick < limit * 60, "{limit}초 안에 못 끝냈다: {} {:?} {:?}", NAMES[room], spots(w), state());
            let before = w.players.iter().flatten().filter(|p| p.state == State::Active).count();
            w.step([w.bot(0), w.bot(1)]);
            falls[room] += before.saturating_sub(w.players.iter().flatten().filter(|p| p.state == State::Active).count());
            let steps: Vec<f32> = w.players.iter().flatten().map(|p| p.pos.distance(p.prev_pos).min(1.0)).collect();
            walked[room] += steps.iter().sum::<f32>() / steps.len().max(1) as f32;
            spent[room] += DT;
        }
        for room in [YARD, FALLS, CURTAIN, GLASS, MOON, UNDER, RAIN, ROSE, STAGE] {
            print!("{} {:.0}초 {:.0}m 떨어짐 {} | ", NAMES[room], spent[room], walked[room], falls[room]);
        }
        let far = walked[..STAGE].iter().sum();
        println!("무대 빼고 {:.0}초 {far:.0}m, 기절 {}", spent[..STAGE].iter().sum::<f32>(), w.faints);
        far
    }

    fn whole_run(players: &[usize]) {
        print!("{players:?}: ");
        assert!(tour(&mut greenhouse(players), 520) > 1200.0);
    }

    /// 이정표마다 그 방을 끝내고 다음 방에 들어서는지 본다. 방을 이어서 끝내는 것은 `whole_run`이 본다.
    fn every_camp(players: &[usize]) {
        let camps = greenhouse(players).level.floor_mut().camps.len();
        for camp in 0..camps {
            let mut w = from_camp(players, camp);
            let start = w.room().unwrap();
            assert!(next_room(&mut w), "{players:?} {camp} {} {:?}", NAMES[start], spots(&w));
            println!("{players:?} {camp} {} {}초", NAMES[start], w.tick / 60);
        }
    }

    #[test]
    fn first_player_finishes_alone() {
        whole_run(&[0]);
        every_camp(&[0]);
    }

    #[test]
    fn second_player_finishes_alone() {
        whole_run(&[1]);
        every_camp(&[1]);
    }

    #[test]
    fn both_finish_together() {
        whole_run(&[0, 1]);
        every_camp(&[0, 1]);
    }

    /// 한 사람이 내내 남고 다른 사람은 `every`틱마다 들어오거나 나간다. 어느 방에서든 막히지 않는다.
    #[test]
    fn joining_or_leaving_never_blocks_the_way() {
        for every in [370, 610, 950, 1500] {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1)] {
                let mut w = greenhouse(players);
                while w.finished.is_none() {
                    assert!(w.tick < 600 * 60, "{every} {i} {} {:?}", NAMES[w.room().unwrap()], spots(&w));
                    if w.tick % every == every - 1 {
                        if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
                    }
                    w.step([w.bot(0), w.bot(1)]);
                }
            }
        }
    }

    #[test]
    fn greenhouse_can_be_finished_with_and_without_the_story() {
        for players in [&[0][..], &[0, 1]] {
            for story in [false, true] {
                let mut w = greenhouse(players);
                w.story = story;
                tour(&mut w, 520);
                assert!(w.party.cleared.contains(&Place::Crystal) && w.faints < 6 * players.len() as u32, "{}", w.faints);
            }
        }
    }

    /// 어느 순간에 끊어도 다음 방으로 가거나 층을 끝낼 수 있어야 한다.
    fn cut_anywhere(players: &[usize]) {
        let mut stuck = vec![];
        let mut w = greenhouse(players);
        while w.finished.is_none() {
            if w.tick.is_multiple_of(300) {
                let mut again = World::new(level());
                assert!(again.restore(&w.save()));
                players.iter().for_each(|&i| again.join(i));
                if !next_room(&mut again) {
                    stuck.push(format!("{players:?} {}틱 {:?} -> {:?}", w.tick, spots(&w), spots(&again)));
                }
            }
            w.step([w.bot(0), w.bot(1)]);
        }
        assert!(stuck.is_empty(), "{stuck:#?}");
    }

    #[test]
    fn no_save_leaves_one_stuck() {
        cut_anywhere(&[0]);
    }

    #[test]
    fn no_save_leaves_two_stuck() {
        cut_anywhere(&[0, 1]);
    }

    fn put(w: &mut World, i: usize, feet: Vec3, facing: Vec3) {
        w.players[i].as_mut().unwrap().seat(feet + Vec3::Y * RADIUS, facing);
    }

    /// 위층의 두 비탈은 어느 줄로 어느 쪽으로 걸어도 턱에 걸리거나 꺼지지 않고(달려서 마루를 넘을 때만 살짝 뜬다), 난간과 우물의 끝에서 밀고 뛰어도 길을 벗어나지 않는다.
    #[test]
    fn both_ramps_carry_everyone_and_let_nobody_out() {
        let up = || {
            let mut w = greenhouse(&[0]);
            w.party.learn(Skill::DoubleJump);
            w.level.blocks.iter_mut().filter(|b| b.look == Look::Crystal).for_each(|b| b.remove());
            w
        };
        let local = |w: &World| w.players[0].as_ref().unwrap().pos - at(CURTAIN, 0.0, RADIUS, 0.0);
        // 길의 가운데에서 바깥쪽으로 `off`만큼 비켜선 줄
        let line = |side: f32, x: f32, off: f32| {
            let c = curtain::ramp(side, x);
            let out = Vec3::new(x - 111.0, 0.0, side * (c.z.abs() + curtain::SHIFT)).normalize();
            c + out * off
        };
        let push = |w: &mut World, way: Vec3, speed: f32, jump: bool| {
            let c = &w.cameras[0];
            let stick = glam::Vec2::new(way.dot(c.right()), way.dot(Vec3::Y.cross(c.right()))) * speed;
            w.step([Input { stick, jump, ..IDLE }, IDLE]);
        };
        for side in [-1.0f32, 1.0] {
            for (from, to) in [(125.0f32, 97.0f32), (97.0, 125.0)] {
                for (off, speed) in [-1.4f32, -0.7, 0.0, 0.7, 1.4].into_iter().flat_map(|o| [0.3, 0.6, 1.0].map(|s| (o, s))) {
                    let mut w = up();
                    let step = (to - from).signum();
                    let start = line(side, from, off);
                    let ground = |p: Vec3| 12.0 + 0.2 * (15.0 - (p.x - 111.0).abs()).max(0.0);
                    put(&mut w, 0, at(CURTAIN, start.x, ground(start) + 0.05, start.z), Vec3::X * step);
                    let mut air = 0;
                    for t in 0..1500 {
                        let p = local(&w);
                        if (p.x - to) * step > -1.0 {
                            break;
                        }
                        push(&mut w, (line(side, p.x + step * 2.0, off) - p).with_y(0.0).normalize(), speed, false);
                        let p = local(&w);
                        air = if w.players[0].as_ref().unwrap().ground.is_none() { air + 1 } else { 0 };
                        assert!(t < 1499 && air < 30 && (-0.1..0.8).contains(&(p.y - ground(p))), "{side} {from} 줄 {off} 빠르기 {speed}: {p} 뜬 틱 {air}");
                    }
                }
            }
            for x in (0..29).map(|n| 97.0 + n as f32) {
                for edge in [-1.0f32, 1.0] {
                    let mut w = up();
                    let start = line(side, x, 0.0);
                    put(&mut w, 0, at(CURTAIN, x, start.y + 0.05, start.z), Vec3::X);
                    for t in 0..150 {
                        push(&mut w, (line(side, x, edge) - start).with_y(0.0), 1.0, t % 25 < 12);
                        let p = local(&w);
                        assert!(p.y > 11.9 && p.z * side > -9.3 && p.z.abs() < 13.6, "{side} {x} {edge}: {p}");
                    }
                }
            }
        }
        // 넓은 뭍에서 사방으로, 우물의 두 끝에서는 우물 쪽으로 민다.
        for (x, z) in [(128.5f32, 5.5f32), (128.5, -5.5), (93.5, 5.5), (93.5, -5.5), (125.0, 0.0), (97.0, 0.0)] {
            for turn in 0..12 {
                let mut w = up();
                put(&mut w, 0, at(CURTAIN, x, 12.6, z), Vec3::X);
                let way = Quat::from_rotation_y(turn as f32 * TAU / 12.0) * Vec3::X;
                for t in 0..90 {
                    push(&mut w, way, 1.0, t % 25 < 12);
                    let p = local(&w);
                    if p.x < 91.5 || p.x > 131.0 {
                        break;
                    }
                    assert!(p.y > 11.9, "{x} {z} {turn}: {p}");
                }
            }
        }
    }

    #[test]
    fn every_door_and_camp_stands_on_firm_ground() {
        let mut w = greenhouse(&[0, 1]);
        let floor = w.level.floor_mut().clone();
        let free = |w: &World, p: Vec3| w.level.blocks.iter().all(|b| b.push_out(p, RADIUS - 0.01).is_none());
        for (n, door) in floor.passages.iter().enumerate() {
            for (side, (at, _)) in door.ends.into_iter().enumerate() {
                w.pass(n, side);
                for i in 0..2 {
                    let p = w.players[i].as_ref().unwrap().pos;
                    assert!(w.level.firm(p - Vec3::Y * RADIUS) && free(&w, p), "문 {n} {side}");
                    // 무대만 구역이 없다.
                    assert_eq!(w.cameras[i].zone.is_some(), floor.room(at) != STAGE, "문 {n} {side}");
                }
            }
        }
        for (n, camp) in floor.camps.iter().enumerate() {
            let start = *camp + Vec3::new(1.4, RADIUS, 1.0);
            assert!(w.level.firm(start - Vec3::Y * RADIUS) && free(&w, start), "이정표 {n}");
            let doors = floor.passages.iter().flat_map(|d| d.ends).map(|e| e.0).chain(floor.doors.iter().map(|d| d.pos));
            assert!(doors.map(|d| d.distance(*camp)).fold(f32::MAX, f32::min) > 1.8, "이정표 {n}이 문 위에 있다");
            assert!(w.level.switches.iter().all(|s| s.pos.distance(*camp) > 1.6), "이정표 {n}");
        }
        for f in &w.level.fruits {
            assert!(free(&w, f.pos), "묻힌 과일 {}", f.pos);
        }
        for c in &floor.coins {
            assert!(w.level.blocks.iter().filter(|b| b.look != Look::Crystal).all(|b| b.push_out(*c, 0.2).is_none()), "묻힌 동전 {c}");
        }
    }

    /// 무대의 문은 테라스의 종으로만 열리고, 종은 동쪽에서만 맞힌다.
    #[test]
    fn nobody_reaches_the_stage_before_the_last_bell() {
        for i in 0..2 {
            let mut w = greenhouse(&[i]);
            w.level.enemies.clear();
            [Skill::Hook, Skill::Dash, Skill::Pound].into_iter().for_each(|s| w.party.learn(s));
            for t in 0..60 * 60 {
                let turn = t as f32 * 0.013;
                let goal = Vec3::new(66.0, 0.0, turn.sin() * 7.0);
                let mut input = Input { stick: walk(&w, i, goal), jump: t % 50 < 30, dash: t % 70 < 2, attack: true, special: i == 1 && t % 50 > 30, ..IDLE };
                if w.players[i].as_ref().unwrap().pos.x < 25.0 {
                    input = w.bot(i);
                }
                w.step([input; 2]);
                assert!(!w.level.group_on(CROWN, w.tick) && w.players[i].as_ref().unwrap().pos.x < 68.0);
            }
        }
    }

    #[test]
    fn magnet_opens_the_iron_door_and_its_treasure_can_be_taken() {
        for (weapon, taken) in [(0, 0), (FLAME, 6)] {
            let mut w = greenhouse(&[0]);
            w.party.own(weapon);
            w.heroes[0].weapon = weapon;
            w.level.enemies.clear();
            put(&mut w, 0, at(CURTAIN, 134.0, 0.0, 0.0), Vec3::X);
            let purse = w.party.purse;
            for t in 0..240 {
                let near = at(CURTAIN, if t % 120 < 60 { 140.0 } else { 145.0 }, 0.0, 0.0);
                w.step([Input { stick: walk(&w, 0, near), attack: true, jump: t % 40 < 3, ..IDLE }, IDLE]);
            }
            assert_eq!(w.party.purse - purse, taken);
        }
    }

    /// 새싹 없이는 어떤 두 번 점프로도 담과 화단을 넘지 못한다.
    #[test]
    fn beds_are_too_high_without_a_bud() {
        let mut walls = vec![(YARD, Vec3::new(18.0, 0.0, 5.5), 7.2, Vec3::X)];
        let mut from = rose::PORCH;
        for to in rose::DRUMS {
            // 앞 기둥의 가장자리에서 6m를 달려 다음 기둥을 곧장 보고 뛴다.
            let way = (to.0 - from.0).with_y(0.0).normalize();
            walls.push((ROSE, from.0 + way * (from.1 - 6.0).max(0.0), to.0.y, way));
            from = to;
        }
        for (room, from, high, way) in walls {
            for again in 15..45 {
                let mut w = greenhouse(&[0]);
                w.level.enemies.clear();
                w.level.floor_mut().blades.clear();
                w.step([IDLE; 2]);
                put(&mut w, 0, at(room, from.x, from.y, from.z), way);
                w.step([IDLE; 2]);
                for t in 0..90 {
                    let goal = w.players[0].as_ref().unwrap().pos + way * 5.0;
                    w.step([Input { stick: walk(&w, 0, goal), jump: t != again, ..IDLE }, IDLE]);
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.pos.y < high || p.ground.is_none(), "{} {high} {}", NAMES[room], p.pos);
                }
            }
        }
    }

    #[test]
    fn only_a_thrown_crate_reaches_the_glass_case() {
        let mut w = greenhouse(&[0, 1]);
        let case = w.level.switches.iter().find(|s| s.group == WIND).unwrap().pos;
        for turn in 8..=16 {
            let way = Quat::from_rotation_y(turn as f32 * TAU / 16.0) * Vec3::X;
            put(&mut w, 0, case + way * (2.45 / way.abs().max_element()), -way);
            for t in 0..90 {
                w.step([Input { stick: walk(&w, 0, case), jump: t != 30, ..IDLE }, IDLE]);
            }
        }
        assert!(!w.level.group_on(WIND, w.tick));
        // 상자를 던져 넣으면 바람이 불고, 새가 선반까지 오른다.
        w.level.crates[0].pos = case + Vec3::Y * 0.7;
        let wind = w.level.floor_mut().winds[0].pos;
        put(&mut w, 1, wind, Vec3::X);
        let shelf = Vec3::new(50.0, 0.0, -6.0);
        for t in 0..300 {
            let high = w.players[1].as_ref().unwrap().pos.y > 11.5;
            let goal = if high || t > 200 { shelf } else { wind };
            let grounded = w.players[1].as_ref().unwrap().ground.is_some();
            w.step([IDLE, Input { stick: walk(&w, 1, goal), jump: t > 5, special: !grounded, ..IDLE }]);
        }
        let p = w.players[1].as_ref().unwrap().pos;
        assert!(p.y > 10.0 && p.distance(shelf) < 12.0, "{p}");
    }

    /// 날던 2P가 유리 상자 위에 내려도 빠지지 않는다.
    #[test]
    fn nobody_falls_into_the_glass_case() {
        let mut w = greenhouse(&[1]);
        let case = w.level.switches.iter().find(|s| s.group == WIND).unwrap().pos;
        put(&mut w, 1, case + Vec3::Y * 10.0, Vec3::X);
        (0..180).for_each(|_| w.step([IDLE; 2]));
        let p = w.players[1].as_ref().unwrap().pos;
        assert!(p.y > 7.0, "{p}");
    }

    #[test]
    fn coin_shelves_need_the_hidden_step_and_the_grown_bud() {
        // 선반의 동전, 뛰어오를 자리, 숨은 발판을 드러낼지, 키울 새싹, 닿는지
        for (shelf, from, ghost, bud, reached) in [
            (Vec3::new(3.9, 7.7, -6.6), Vec3::new(7.7, 1.5, -6.2), true, None, true),
            (Vec3::new(3.9, 7.7, -6.6), Vec3::new(7.7, 0.0, -6.2), false, None, false),
            (at(FALLS, 1.2, 7.8, 66.3), at(FALLS, 8.5, 3.3, 67.0), false, Some(1), true),
            (at(FALLS, 1.2, 7.8, 66.3), at(FALLS, 8.5, 0.5, 67.0), false, Some(1), false),
        ] {
            let mut taken = false;
            for again in 18..45 {
                let mut w = greenhouse(&[0]);
                w.step([IDLE; 2]);
                if ghost {
                    w.level.blocks.iter_mut().filter(|b| b.look == Look::Ghost).for_each(|b| b.reveal());
                }
                if let Some(n) = bud.filter(|_| reached) {
                    let bud = &w.level.floor_mut().sprouts[n];
                    let (block, high) = (bud.block, bud.high);
                    w.level.blocks[block].center = high;
                    w.level.floor_mut().sprouts[n].wake(0);
                }
                put(&mut w, 0, from, Vec3::NEG_X);
                w.step([IDLE; 2]);
                for t in 0..90 {
                    let stick = if t > 15 { walk(&w, 0, shelf) } else { Vec2::ZERO };
                    w.step([Input { stick, jump: t != again && t > 2, ..IDLE }, IDLE]);
                }
                taken |= !w.level.floor_mut().coins.iter().any(|c| c.distance(shelf) < 1.0);
            }
            assert_eq!(taken, reached, "{shelf} {from}");
        }
    }

    /// 어느 무기를 들고 언제 도착해도 새싹을 타고 올라간다.
    #[test]
    fn buds_grow_for_every_weapon() {
        for (weapon, late) in [(0, 0), (GUST, 20), (FLAME, 0), (FLAME, 45), (FLAME, 90)] {
            let mut w = greenhouse(&[0]);
            w.party.own(weapon);
            w.heroes[0].weapon = weapon;
            (0..late).for_each(|_| w.step([IDLE; 2]));
            while w.room() != Some(STAGE) {
                assert!(w.tick < 300 * 60, "{weapon} {late} {} {:?}", NAMES[w.room().unwrap()], spots(&w));
                w.step([w.bot(0), w.bot(1)]);
            }
        }
    }

    /// 한 스위치가 떨어진 것들을 열면 컷을 나눠 저마다 가까이서 비춘다.
    #[test]
    fn far_apart_gates_get_their_own_shots() {
        use crate::cinema::tests::{each_part_gets_a_shot, visit};
        each_part_gets_a_shot(visit(crate::castle::Place::Crystal), CROWN, 80.0, 2);
    }
}
