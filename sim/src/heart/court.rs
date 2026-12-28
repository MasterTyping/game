//! 기운 앞마당. 땅이 꺼지며 성벽 길이 조각나, 돌판들이 저마다 다른 쪽으로 기운 채 구덩이 위를 휘어 돈다.
//!
//! 가운데의 긴 쇠다리는 굴대에 얹힌 널이라 서쪽 끝이 들려 있다. 들린 끝을 내려찍으면 눕고, 끝에 맨 사슬이 건너편 문루의 쇠창살을 끌어 올린다.
//! 여기서 배운 내려찍기로 다음의 매달린 방(`layout::stump`)을 굴린다. 돌아오는 길은 북쪽 벽에 붙은 무너진 회랑이다.

use glam::{Quat, Vec2, Vec3};

use super::layout::*;
use super::slam::{self, CATCH, CREAK, LOOSE, SLAM};
use crate::camera::{Shot, View, Way};
use crate::castle::{DOOR_HEIGHT, HEDGE};
use crate::level::{Block, EnemyKind, Level, Look, Switch, SwitchKind};
use crate::rooms::{bell, slide};
use crate::rpg::{Element, Event};
use crate::turn::Motion;
use crate::works::Deed;
use crate::{RADIUS, World};

/// 처음 닿는 둑의 동쪽 끝.
pub const SHORE: f32 = 16.0;
/// 널이 누웠을 때의 윗면, 길이와 너비의 절반, 쉴 때 기운 각도.
const LEVEL: f32 = 2.2;
pub const LEAF: [f32; 2] = [7.0, 3.3];
const TILT: f32 = 0.245;
/// 널의 서쪽 끝에 달린 쇠추의 두께와 높이.
pub const WEIGHT: Vec2 = Vec2::new(0.7, 2.1);
/// 널의 굴대는 윗면에서 이만큼 밑이다.
pub const SUNK: f32 = 0.6;
/// 문루의 가운데(발치)와 두께의 절반, 문의 반폭과 높이, 양쪽 탑까지의 반폭과 높이.
pub const GATE: Vec3 = Vec3::new(COURT + 49.0, 2.35, 7.64);
pub const DEEP: f32 = 1.5;
pub const DOOR: [f32; 2] = [2.1, 4.6];
pub const TOWER: [f32; 2] = [5.2, 10.5];

/// 둑에서 둑까지 남쪽으로 휜 길의 한 자리. `deg`는 휜 길의 꼭대기에서 잰 각도다.
pub(super) fn arc(deg: f32, y: f32) -> Vec3 {
    let (sin, cos) = deg.to_radians().sin_cos();
    Vec3::new(COURT + 43.0 + 49.56 * sin, y, 49.56 * cos - 41.56)
}

/// `x`에서 휜 길의 가운데 z.
fn bend(x: f32) -> f32 {
    (49.56f32.powi(2) - (x - COURT - 43.0).powi(2)).sqrt() - 41.56
}

/// 기운 돌판 하나: 윗면의 가운데, 방향, 길이와 너비.
#[derive(Clone, Copy, Debug)]
pub struct Plate {
    pub at: Vec3,
    pub rot: Quat,
    pub size: Vec2,
}

/// `from`에서 `to`로 이어지는 돌판. `roll`(도)이 양수면 남쪽이 처진다.
fn plate(from: Vec3, to: Vec3, roll: f32, wide: f32) -> Plate {
    let way = to - from;
    let turn = Quat::from_rotation_y((-way.z).atan2(way.x)) * Quat::from_rotation_z(way.y.atan2(way.with_y(0.0).length()));
    Plate { at: from.midpoint(to), rot: turn * Quat::from_rotation_x(roll.to_radians()), size: Vec2::new(way.length(), wide) }
}

/// 휜 길의 돌판 다섯. 둘째와 셋째 사이에 널이 걸린다.
pub fn plates() -> [Plate; 5] {
    [
        plate(arc(-33.3, 0.0), arc(-24.4, 0.7), 4.0, 8.6),
        plate(arc(-23.9, 0.8), arc(-12.0, 2.0), -3.5, 8.2),
        plate(arc(5.2, 2.2), arc(15.4, 3.0), 3.0, 8.4),
        plate(arc(15.9, 3.1), arc(25.4, 5.2), -4.5, 8.0),
        plate(arc(25.8, 5.3), arc(33.2, BANK), 2.5, 9.0),
    ]
}

/// 북쪽 벽에 붙은 회랑의 남은 바닥 셋. 서쪽 것에 나가는 문이 있어 반듯하다.
pub fn gallery() -> [Plate; 3] {
    let v = |x: f32, y: f32| Vec3::new(COURT + x, y, -4.5);
    [plate(v(24.0, TERRACE), v(40.4, TERRACE), 0.0, 7.0), plate(v(41.0, TERRACE + 0.1), v(50.2, TERRACE + 0.5), 3.0, 6.6), plate(v(53.4, TERRACE + 0.9), v(59.2, TERRACE + 0.5), -4.0, 6.2)]
}

/// 널의 굴대와, 누웠을 때의 방향.
pub fn pivot() -> (Vec3, Quat) {
    let way = arc(1.0, 0.0) - arc(-7.8, 0.0);
    (arc(-3.4, LEVEL - SUNK), Quat::from_rotation_y((-way.z).atan2(way.x)))
}

/// 쉴 때의 방향. 여기서 `TILT`만큼 돌면 눕는다.
pub fn rest() -> Quat {
    pivot().1 * Quat::from_rotation_z(-TILT)
}

#[derive(Clone, Default, Debug)]
pub struct Leaf {
    pub set: usize,
    lamp: usize,
    speed: f32,
    struck: bool,
}

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(COURT + x, y, z);
    let ([north, south], east) = (super::layout::DEEP, SPANS[0][1] - COURT);
    l.ground([COURT, COURT + SHORE], [north, south]);
    // 처음 닿는 둑에만 담이 남았고, 그 동쪽은 남쪽 뜰까지 통째로 꺼졌다.
    for ([a, b], [n, s], high) in [([-1.0, 0.0], [north, south], 10.0), ([east, east + 1.0], [north, south], 10.0), ([-1.0, SHORE], [north - 1.0, north], 2.0), ([-1.0, SHORE], [south, south + 1.0], HEDGE)] {
        l.wall(v(a, -2.0, n), v(b, high, s), if high > HEDGE { Look::Prop } else { Look::Hedge });
        unseen(l, v(a, high, n), v(b, SKY, s));
    }
    for ([a, b], [n, s]) in [([SHORE, east + 1.0], [north - 1.0, north]), ([STUMP[0], east + 1.0], [south, south + 1.0]), ([STUMP[0], STUMP[0] + 1.0], [south, YARDS_END]), ([SHORE - 1.0, SHORE], [south + 1.0, YARDS_END]), ([SHORE - 1.0, STUMP[0] + 1.0], [YARDS_END, YARDS_END + 1.0])] {
        unseen(l, v(a, PIT, n), v(b, SKY, s));
    }
    l.lower(v(-0.5, 1.0, 0.0), HEDGE);
    // 물의 대롱으로 씨앗 둘을 키우면 오르는 다락
    l.wall(v(9.6, LOFT - 0.6, north), v(15.4, LOFT, -3.8), Look::Prop);
    seed(l, v(4.8, 1.35, -4.8));
    seed(l, v(7.6, 3.55, -4.8));
    for (p, thick) in plates().into_iter().map(|p| (p, 0.5)).chain(gallery().into_iter().map(|p| (p, 0.35))) {
        l.blocks.push(Block { center: p.at - p.rot * Vec3::Y * thick, half: Vec3::new(p.size.x / 2.0, thick, p.size.y / 2.0), rot: p.rot, look: Look::Stage });
    }
    leaf(l);
    gate(l);
    // 문루를 지난 데서 남쪽으로 떨어져 나간 뜰. 조각을 밟고 오르면 탑 밑동 앞의 둑으로 이어진다.
    for ([west, east], z, y) in [([51.0, 57.0], [15.4, 22.0], 4.0), ([60.0, 66.6], [14.0, 26.0], 5.2)] {
        isle(l, [COURT + west, COURT + east], z, y);
    }
    l.wall(v(61.0, 5.2, 20.0), v(65.6, 7.8, 24.6), Look::Prop);
    l.mover(v(69.8, 5.2, 16.0), v(73.0, BANK, 11.4), Vec2::splat(4.0), 6.0, 0.0);
    stump(l);
    // 회랑의 동쪽 끝은 쇠문이 막는다.
    l.wall(v(62.0, TERRACE - 0.7, north), v(73.0, TERRACE, -1.0), Look::Stage);
    for [n, s] in [[north, -6.5], [-2.5, -1.0]] {
        l.wall(v(35.5, TERRACE, n), v(36.5, TERRACE + 6.0, s), Look::Stage);
    }
    l.wall(v(35.5, TERRACE + DOOR_HEIGHT, -6.5), v(36.5, TERRACE + 6.0, -2.5), Look::Stage);
    unseen(l, v(35.5, TERRACE + 6.0, north), v(36.5, SKY, -1.0));
    sealed(l, COURT + 36.0, TERRACE, -4.5, Element::Fire);
    for (n, x) in [47.8, 43.6].into_iter().enumerate() {
        stone(l, v(x, TERRACE + 9.0, -4.5), TERRACE + 0.3, n as u32 * 100);
    }
    l.net([COURT + 24.0, COURT + 62.0], [north, -1.0], 8.6);

    let [first, second, third, fourth, fifth] = plates();
    l.add_enemy(EnemyKind::Chaser, v(11.0, 0.6, 2.5), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(72.6, BANK + 0.6, -4.0), Vec3::Z);
    l.add_enemy(EnemyKind::Spiky, v(110.4, BANK + 0.6, 3.0), Vec3::Z);
    for (at, big) in [(v(8.0, 0.8, 4.5), false), (v(14.2, LOFT + 0.8, -5.6), true), (fourth.at + fourth.rot * Vec3::new(1.0, 0.8, 2.8), false), (v(109.6, TERRACE + 0.8, 3.4), false), (v(31.5, TERRACE + 0.8, -3.0), true)] {
        l.add_fruit(at, big);
    }
    for (p, step, count) in [(first, 2.2, 3), (second, 2.4, 3), (third, 2.2, 2), (fifth, 2.0, 2)] {
        coins(l, p.at + p.rot * Vec3::new(step * (1.0 - count as f32) / 2.0, 0.7, 0.0), p.rot * Vec3::X * step, count);
    }
    coins(l, v(10.6, LOFT + 0.7, -5.4), Vec3::X, 3);
    coins(l, v(105.6, TERRACE + 0.7, 3.4), Vec3::X * 1.6, 2);
    coins(l, v(62.2, 8.5, 22.3), Vec3::X * 1.2, 3);
    coins(l, v(54.0, 4.7, 17.0), Vec3::Z * 2.0, 2);
    coins(l, v(87.0, BANK + 0.7, 5.0), Vec3::X * 4.0, 3);
    coins(l, v(58.4, TERRACE + 1.4, -4.2), Vec3::X * -2.0, 3);
    l.floor_mut().camps.extend([v(4.0, 0.0, -3.0), third.at, v(63.6, TERRACE, -5.5)]);
    cameras(l);
}

/// 굴대에 얹힌 널. 처음에는 서쪽 끝이 들려 있다.
fn leaf(l: &mut Level) {
    let (at, turn) = pivot();
    let half = Vec3::new(LEAF[0], 0.3, LEAF[1]);
    // 들린 끝에는 쇠추가 달려, 널 밑으로 걸어 들어가다 구덩이에 빠지지 않는다.
    let blocks = [(Vec3::Y * (SUNK - half.y), half), (Vec3::new(WEIGHT.x / 2.0 - LEAF[0], SUNK - WEIGHT.y / 2.0, 0.0), Vec3::new(WEIGHT.x / 2.0, WEIGHT.y / 2.0, LEAF[1]))].map(|(off, half)| {
        l.blocks.push(Block { center: at + rest() * off, half, rot: rest(), look: Look::Stage });
        l.blocks.len() - 1
    });
    let set = l.turning(&blocks, Motion::Turn { at, axis: turn * Vec3::Z, angle: TILT }, plates()[1].at);
    l.switches.push(Switch { kind: SwitchKind::Landing, ..bell(LIST, at, None) });
    let lamp = l.switches.len() - 1;
    l.floor_mut().heart.leaf = Leaf { set, lamp, ..Leaf::default() };
}

/// 널 건너편의 문루와, 그 양쪽 허공을 막은 벽. 회랑으로 뛰어올라 돌아가지도 못한다.
fn gate(l: &mut Level) {
    let ([wide, tall], [out, top]) = (DOOR, TOWER);
    let [north, south] = [super::layout::DEEP[0], YARDS_END];
    let at = |x: f32, y: f32, z: f32| Vec3::new(GATE.x + x, y, GATE.z + z);
    for side in [-1.0, 1.0f32] {
        let (a, b) = (side * wide, side * out);
        l.wall(at(-DEEP, -3.0, a.min(b)), at(DEEP, top, a.max(b)), Look::Stage);
    }
    l.wall(at(-DEEP, GATE.y + tall, -wide), at(DEEP, top, wide), Look::Stage);
    unseen(l, at(-DEEP, top, -out), at(DEEP, SKY, out));
    // 돌판 밑으로 매달려 지나가지도 못한다.
    unseen(l, at(-DEEP, PIT, -out), at(DEEP, 1.5, out));
    unseen(l, at(-0.5, PIT, out), at(0.5, SKY, south - GATE.z));
    unseen(l, at(-0.5, PIT, -1.0 - GATE.z), at(0.5, SKY, -out));
    unseen(l, at(-0.5, PIT, north - GATE.z), at(0.5, TERRACE - 0.6, -1.0 - GATE.z));
    // 회랑은 이 문의 서쪽에서 남쪽과 서쪽이 막혀 있다.
    let v = |x: f32, y: f32, z: f32| Vec3::new(COURT + x, y, z);
    unseen(l, v(23.5, TERRACE - 0.7, -1.0), v(GATE.x + 0.5, SKY, -0.6));
    unseen(l, v(23.5, TERRACE - 0.7, north), v(24.0, SKY, -1.0));
    let bars = l.wall(at(-0.2, GATE.y - 0.4, -wide), at(0.2, GATE.y + tall, wide), Look::Gate(LIST));
    slide(l, LIST, bars, Vec3::Y * (tall + 0.2), true);
    // 널과 쇠창살은 늘 한 화면에 있어 따로 비추지 않는다.
    l.beat(LIST, 0, View::behind(Vec3::X));
}

fn cameras(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(COURT + x, y, z);
    let north = super::layout::DEEP[0];
    let line = |way: Vec3, shot: Shot| View::Chase { way: Way::Line(way.normalize()), shot };
    // 비탈을 올라 윗길에 서면 서쪽으로 돌아 회랑 끝의 문까지 간다. 길에서 뛰어오른 사람의 화면은 돌리지 않으려고 윗길의 바닥이 있는 데만 잡는다.
    let back = View::along(&[v(79.0, 0.0, -4.5), v(29.5, 0.0, -4.5), v(29.5, 0.0, -8.0)]);
    for (low, high) in [(v(50.0, TERRACE + 0.3, north), v(73.0, SKY, -1.0)), (v(68.0, TERRACE + 0.3, -1.0), v(73.0, SKY, 6.0)), (v(73.0, TERRACE + 0.3, 1.3), v(76.0, SKY, 6.0)), (v(23.0, 8.5, north), v(50.0, SKY, -1.0))] {
        l.zone(low, high, back);
    }
    // 구르는 방은 트인 남쪽에서 통째로 본다.
    l.both(v(STUMP[0], -20.0, north), v(113.0, SKY, super::layout::DEEP[1] + 1.0), WHOLE);
    // 널 앞에서는 들린 끝과 사슬과 쇠창살이 한 화면에 든다.
    l.both(v(30.5, -20.0, -1.0), v(GATE.x + 1.0, SKY, 14.0), line(Vec3::new(0.62, 0.0, -0.78), Shot { back: 17.0, up: 6.5, ahead: 3.0, aim: 1.6, lens: 58.0, solid: false }));
    // 문루를 막 지난 사람은 옆에서 본다. 뒤에서 보면 문루가 화면을 채운다.
    l.both(v(GATE.x + 1.0, -20.0, -1.0), v(57.5, SKY, 13.0), line(Vec3::new(0.12, 0.0, -1.0), Shot { back: 15.0, up: 6.5, ahead: 3.0, aim: 2.0, lens: 60.0, solid: false }));
    l.shot(v(SHORE - 3.0, -20.0, -4.0), v(30.5, SKY, 14.0), line(Vec3::new(1.0, 0.0, 0.12), Shot { back: 12.0, up: 5.5, ahead: 2.0, aim: 2.0, lens: 62.0, solid: false }));
    // 그 다음부터는 매달린 방이 길 끝에 떠 있다.
    l.shot(v(57.5, -20.0, -1.0), v(70.5, SKY, 13.0), line(Vec3::new(1.0, 0.0, -0.3), Shot { back: 12.0, up: 4.5, ahead: 2.0, aim: 3.4, lens: 62.0, solid: false }));
    l.zone(v(-1.0, -20.0, north), v(112.0, SKY, YARDS_END), View::behind(Vec3::X));
    // 멎은 화면 속에서 멀리 매달린 방 하나가 돌다가 멈춘다.
    l.floor_mut().reveals.push((0, View::fixed(v(46.0, 20.0, 27.0), v(84.0, 12.0, -2.0))));
}

/// 찍힌 널은 눕고, 아니면 도로 기운다. 살살 밟히면 조금 출렁인다.
pub(super) fn step(w: &mut World) {
    if w.room() != Some(0) {
        return;
    }
    let on = w.level.group_on(LIST, w.tick);
    let mut leaf = w.level.floor_mut().heart.leaf.clone();
    let value = w.level.floor_mut().sets[leaf.set].value;
    leaf.speed += if on { 0.0008 } else { -0.0006 };
    let next = (value + leaf.speed).clamp(0.0, 1.0);
    if !w.turn(leaf.set, next) || next == 0.0 || next == 1.0 {
        leaf.speed = 0.0;
    }
    if leaf.struck && next == 1.0 {
        leaf.struck = false;
        w.notify(Event::Cue(CATCH), arc(4.6, LEVEL));
    }
    w.level.floor_mut().heart.leaf = leaf;
}

/// `i`번이 널을 밟았다. 들린 서쪽을 세게 밟으면 눕는다.
pub(super) fn deed(w: &mut World, i: usize, deed: Deed) {
    let force = match deed {
        Deed::Pound => slam::THUD,
        // 1P에게는 내려찍기가 있으므로 뛰어내린 것으로는 눕히지 않는다.
        Deed::Land(speed) if i == 1 => speed,
        _ => 0.0,
    };
    let Some(pos) = w.players[i].as_ref().filter(|_| force > slam::TAP).map(|p| p.pos) else { return };
    let floor = w.level.floor.as_ref().expect("층 안이다");
    let leaf = &floor.heart.leaf;
    if w.level.group_on(LIST, w.tick) || !floor.sets[leaf.set].blocks.iter().any(|b| w.level.blocks[b.0].holds(pos)) {
        return;
    }
    let (at, turn) = pivot();
    let hard = force >= slam::THUD;
    let down = hard && (pos - at).dot(turn * Vec3::X) < -1.5;
    let lamp = leaf.lamp;
    let leaf = &mut w.level.floor_mut().heart.leaf;
    leaf.speed = 0.011;
    leaf.struck = down;
    if down {
        w.level.switches[lamp].on_until = u32::MAX;
        w.notify(Event::Cue(LOOSE), at);
    }
    w.notify(Event::Cue(if hard { SLAM } else { CREAK }), pos - Vec3::Y * RADIUS);
}

impl super::bot::Heart<'_> {
    /// 휜 길을 따라 동쪽 둑까지 간다. 널은 1P가, 혼자면 있는 사람이 찍는다.
    pub(super) fn listing(&self) -> crate::Input {
        let (w, p, side) = (self.b.w, self.b.p, self.lane());
        let feet = self.b.feet();
        let x = feet.x - COURT;
        let on = |ahead: f32| Vec3::new(COURT + ahead, feet.y, bend(COURT + ahead) + side * 0.8);
        if self.b.on(LIST) || x < 28.5 {
            let to = on((x + 4.0).min(if self.b.on(LIST) { 72.0 } else { 30.0 }));
            return if self.b.on(LIST) && x > 31.0 && feet.y < 1.0 { self.leap(to.with_y(LEVEL)) } else { self.b.go(to.x, to.y, if x < SHORE - 2.0 { side * 0.8 } else { to.z }) };
        }
        if !w.solo() && self.b.i == 1 {
            return self.b.go(COURT + 30.0, feet.y, bend(COURT + 30.0) + 1.0);
        }
        let spot = Vec3::new(COURT + 35.0, 3.5, bend(COURT + 35.0));
        match (spot - feet).with_y(0.0).length() {
            // 널 밑의 남은 틈으로 떨어지지 않게 들린 끝 위로 뛰어오른다.
            _ if x < 33.4 && p.ground.is_some() => self.leap(spot),
            far if far > if p.ground.is_some() { 1.0 } else { 1.3 } => if p.ground.is_some() { self.b.walk(spot) } else { self.leap(spot) },
            _ => self.thump(true),
        }
    }
}
