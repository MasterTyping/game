//! 매달려 구르는 방. 둥근 탑을 썰어 낸 돌 테 속에 네모난 방이 있고, 네 면이 저마다 다른 방이라 구를 때마다 다른 바닥을 밟는다.
//!
//! 1P가 찍을 자리는 두드려 만든 청동 바닥쇠, 2P가 맬 자리는 덩굴이 감긴 쇠고리다. 톱니에 걸리면 비탈이 이어지는 쪽의 등이 켜진다.

use glam::{Quat, Vec3};
use sim::World;
use sim::heart::layout::{AXLE, BANK, STUMP, TERRACE, YARD};
use sim::heart::slam::{CATCH, CREAK, Cradle, DEEP, HALF, DROPPED, LOOSE, SLAM, SNAG};
use sim::heart::well::MID;
use sim::rpg::Element;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI, TAU};

use super::{THEME, VEIL};
use crate::dressing::{gothic, heart as relics};
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, GLOW, Instance, PLAIN, RUNE};
use crate::shapes::Shape::{self, *};
use crate::{devices, forms::{self, tinted}, fx};

pub(super) const EMBER: u32 = 0xffb050;

/// 걸을 길의 돌은 뒤의 벽보다 밝아 먼저 보인다.
pub(super) fn path(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, (hex(VEIL) * Vec3::new(1.6, 1.62, 1.6)).extend(1.0), BRICK));
}

pub(super) fn stone(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, hex(VEIL).extend(1.0), BRICK));
}

pub(super) fn candle(out: &mut Vec<Instance>, foot: Vec3) {
    gothic::candelabrum(out, foot, Quat::from_rotation_y(foot.x), hex(gothic::style(sim::castle::Place::Heart).lamp));
}

/// 움직이지 않는 것: 둑과 다리, 비탈을 받는 발코니, 쇠 활, 쇠창살의 문루.
pub fn decor(out: &mut Vec<Instance>) {
    let v = Vec3::new;
    let still = Quat::IDENTITY;
    let [west, east] = STUMP;
    let face = AXLE.z + DEEP[1] + 0.3;
    for [a, b] in [[70.0, west], [east, 112.0]] {
        stone(out, Causeway, v((a + b) / 2.0, BANK, 0.0), still, v((b - a) / 4.83, 1.0, 16.0 / 13.6));
        let mut rig = Rig { material: BRICK, ..Rig::new(out, v((a + b) / 2.0, BANK - 0.9, 0.0), still) };
        rig.part(Box, [0.0, -10.5, 0.0], [b - a - 0.3, 21.0, 15.7], THEME.wall.1);
        // 구덩이 쪽의 막힌 홍예
        let (x, side) = if a < 80.0 { (b - 0.12, FRAC_PI_2) } else { (a + 0.12, -FRAC_PI_2) };
        for z in [-5.2, 0.0, 5.2] {
            stone(out, HallArcade, v(x, BANK - 7.0, z), Quat::from_rotation_y(side), v(0.65, 1.3, 0.8));
        }
    }
    for (span, south, count) in [([west, 84.0], 8.0, 2), ([84.0, 99.0], 6.4, 4), ([99.0, east], 8.0, 2)] {
        let long = (span[1] - span[0]) / count as f32;
        for n in 0..count {
            // 다리의 윗면은 희고 차갑게 칠해, 갈색 옷의 2P가 묻히지 않는다.
            path(out, BankDeck, v(span[0] + (n as f32 + 0.5) * long, BANK, (face + south) / 2.0), still, v(long / 4.0 * if n % 2 == 0 { 1.0 } else { -1.0 }, 1.0, (south - face) / 6.7));
        }
    }
    for x in [80.0, 91.5, 103.0] {
        stone(out, TierPier, v(x, BANK - 1.6, 4.2), still, v(1.0, 1.2, 1.0));
    }
    stone(out, BankDeck, v(70.5, TERRACE, 2.5), still, v(1.25, 0.5, 7.0 / 6.7));
    stone(out, BankLedge, v(75.5, TERRACE, (face + 6.0) / 2.0), still, v(1.0, 0.6, 1.0));
    stone(out, BankLedge, v(108.0, TERRACE, (face + 6.0) / 2.0), still, v(1.6, 1.0, 1.0));
    for foot in [v(77.4, TERRACE, 5.5), v(68.6, TERRACE, 5.5), v(104.6, TERRACE, 5.5), v(82.8, BANK, 7.4), v(100.2, BANK, 7.4), v(71.0, BANK, -7.2), v(108.0, BANK, -7.2)] {
        candle(out, foot);
    }
    // 꺼진 바닥 밑에도 성이 이어진다. 불 켜진 옛 창과, 다리 밑에 매단 긴 사슬등.
    for x in [78.5, 85.0, 91.5, 98.0, 104.5] {
        gothic::window(out, v(x, -3.0, -7.7), still, [3.0, 5.0], VEIL, Some(hex(0xd08a4a)));
    }
    for (x, y) in [(83.5, 3.0), (88.0, 0.6), (96.0, 2.2), (100.5, -0.4)] {
        relics::lamp(out, v(x, y, 3.4), still, 1.5);
        devices::cord(out, CordChain, v(x, y, 3.4), v(x, BANK - 1.5, 3.4), 1.0);
    }
    // 테라스로 드는 문루. 쇠창살은 `devices::gate`가 그린다.
    out.push(instance(ScreenPortal, v(67.0, TERRACE, -4.5), Quat::from_rotation_y(FRAC_PI_2), v(7.0 / 8.0, 1.0, 1.6), hex(VEIL).extend(1.0), BRICK));
    for x in [64.0, 70.0] {
        relics::lamp(out, v(x, TERRACE + 9.0, -4.5), still, 1.3);
    }
    // 통 위의 쇠 활과, 그것을 지붕에 매단 사슬
    out.push(instance(ToothRail, AXLE, still, Vec3::ONE, Vec3::splat(1.5).extend(1.0), PLAIN));
    for a in [-44.0f32, -15.0, 15.0, 44.0] {
        let turn = Quat::from_rotation_z(-a.to_radians());
        let from = AXLE + turn * Vec3::Y * 16.9 + Vec3::Z * 1.35;
        devices::cord(out, CordChain, from, from.with_y(41.0), 3.2);
    }
}

/// 한 면을 바닥으로 삼은 방의 살림. 가운데 벽감에 들고, 모두 벽에 못 박혀 함께 구른다.
fn furnish(rig: &mut Rig, face: usize) {
    let v = Vec3::new;
    let low = v(0.0, -HALF, DEEP[0] - 0.7);
    match face {
        // 예배실: 두건을 쓴 석상과 촛대
        0 => {
            rig.lucent(HoodedStatue, low + Vec3::Z * 0.45, Quat::IDENTITY, Vec3::splat(1.75), hex(0xd8d4e0));
            for x in [-1.45, 1.45] {
                rig.turned(IronCandelabrum, low + v(x, 0.0, 0.45), Quat::IDENTITY, Vec3::splat(0.9), Vec3::splat(1.8));
            }
        }
        // 서재
        1 => rig.turned(Bookcase, low, Quat::IDENTITY, v(1.6, 1.15, 1.1), Vec3::splat(1.5)),
        // 난로. 거꾸로 서도 불이 꺼지지 않는다.
        2 => {
            for (x, z, turn) in [(-0.5, 0.35, 0.2), (0.45, 0.4, -0.3), (0.0, 0.3, 1.4)] {
                rig.turned(Woodlog, low + v(x, 0.05 + z * 0.2, z), Quat::from_rotation_y(turn), Vec3::splat(1.8), Vec3::ONE);
            }
        }
        // 의상실: 큰 거울과 의자
        _ => {
            rig.turned(MirrorFrame, low + Vec3::Z * 0.1, Quat::IDENTITY, Vec3::splat(1.8), Vec3::splat(1.3));
            rig.turned(Armchair, low + v(-1.1, 0.0, 0.5), Quat::from_rotation_y(PI - 0.5), Vec3::splat(1.3), Vec3::ONE);
        }
    }
}

pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    for c in floor.heart.cradles.iter().filter(|c| c.half == HALF) {
        if near(world, c) {
            room(out, c, world, floor.sets[c.set].place(t, (c.at, Quat::IDENTITY)).1, time);
        }
    }
}

/// 멀리 있는 방은 그리지 않는다. 아무도 없는 세계는 양을 재는 시험이라 그린다.
pub(super) fn near(world: &World, c: &Cradle) -> bool {
    let Some(floor) = &world.level.floor else { return false };
    world.players.iter().all(Option::is_none) || world.players.iter().flatten().any(|p| floor.room(p.pos) == floor.room(c.at) && p.pos.distance(c.at) < 95.0)
}

fn room(out: &mut Vec<Instance>, c: &Cradle, world: &World, turn: Quat, time: f32) {
    let v = Vec3::new;
    let warm = hex(EMBER);
    let floors = [StumpFlags, StumpPlanks, StumpPanels, StumpFlags];
    let mut rig = Rig::new(out, c.at, turn);
    // 벽돌의 결은 세계에 붙어 있어 구르는 것에 쓰면 미끄러진다. 정점의 빛깔만 쓴다.
    rig.turned(StumpTower, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, v(1.12, 1.03, 0.95));
    rig.turned(StumpHorns, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.2));
    rig.turned(StumpBack, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, v(1.15, 1.06, 1.0));
    // 뒷벽의 둥근 창. 달빛이 비쳐, 구르는 것이 멀리서도 보인다.
    let rose = v(2.3, 2.3, 1.2);
    rig.turned(Rose, Vec3::Z * (DEEP[0] - 0.7), Quat::IDENTITY, rose, Vec3::splat(1.1));
    rig.material = GLOW;
    rig.turned(RoseGlass, Vec3::Z * (DEEP[0] - 0.7), Quat::IDENTITY, rose, hex(0xd8c8ff));
    rig.material = PLAIN;
    for (face, floor) in floors.into_iter().enumerate() {
        let side = Quat::from_rotation_z(face as f32 * FRAC_PI_2);
        rig.turned(floor, side * v(0.0, -HALF, 0.0), side, Vec3::ONE, [Vec3::splat(1.25), Vec3::splat(1.5), Vec3::splat(1.6), v(1.35, 1.15, 1.05)][face]);
        for x in [-7.2, 7.2] {
            rig.lucent(StrikeDisc, side * v(x, -HALF, -1.0), side, Vec3::ONE, Vec3::splat(1.1));
        }
        rig.rot = turn * side;
        furnish(&mut rig, face);
        rig.rot = turn;
    }
    for (n, r) in c.rings().enumerate() {
        let hook = world.level.anchors[r].pos;
        let local = turn.inverse() * (hook - c.at);
        rig.lucent(VineRing, local, Quat::from_rotation_z(n as f32 * 1.3), Vec3::ONE, Vec3::splat(1.3));
    }
    // 켜진 불과 빛은 구르지 않고 위로 탄다.
    let spot = |p: Vec3| c.at + turn * p;
    let up = |face: usize| (turn * Quat::from_rotation_z(face as f32 * FRAC_PI_2) * Vec3::Y).y;
    for (n, (x, y)) in [(-7.5, -3.6), (7.5, -3.6), (-7.5, 3.6), (7.5, 3.6)].into_iter().enumerate() {
        let at = spot(v(x, y, DEEP[0] + 0.25));
        rig.turned(Sconce, v(x, y, DEEP[0] - 0.15), Quat::IDENTITY, Vec3::splat(1.2), Vec3::splat(1.6));
        fx::flame(rig.out, at + Vec3::Y * 0.25, 0.8, 1.0, n as u32 * 7);
        fx::sprite(rig.out, at + Vec3::Y * 0.3, 4.5, (warm, 0.30 + 0.05 * (time * 7.0 + n as f32 * 2.0).sin()), (0, 0.0, 0.0));
    }
    let hearth = spot(Quat::from_rotation_z(PI) * v(0.0, -HALF + 0.55, DEEP[0] - 0.3));
    fx::flame(rig.out, hearth, 2.4, 1.0, 91);
    fx::sprite(rig.out, hearth + Vec3::Y * 0.6, 7.0, (warm, 0.42), (0, 0.0, 0.0));
    // 밟고 있는 면의 바닥쇠만 달아오른다. 찍으면 구르는 쪽이 다르므로 두 끝이 함께 빛난다.
    let pulse = 0.55 + 0.25 * (time * 3.0).sin();
    for face in (0..4).filter(|&f| up(f) > 0.8) {
        let lie = turn * Quat::from_rotation_z(face as f32 * FRAC_PI_2);
        for x in [-7.2, 7.2] {
            beckon(rig.out, world, (c.at + lie * v(x, -HALF, -1.0), lie, 1.0), EMBER, if c.pawled() { 0.2 } else { pulse }, time);
        }
    }
    calls(rig.out, c, world, time);
    // 쇠 활의 두 등. 오른쪽 톱니에 걸리면 방의 서쪽이 들린다.
    for side in [-1.0, 1.0] {
        let at = c.at + Quat::from_rotation_z(-side * FRAC_PI_6) * Vec3::Y * 17.3 + Vec3::Z * 1.6;
        let lit = c.caught() && c.westward() == (side > 0.0);
        arc_lamp(rig.out, at, 1.0, lit, time);
        fx::sprite(rig.out, at, if lit { 7.0 } else { 2.4 }, (warm, if lit { 0.9 } else { 0.25 }), (0, 0.0, 0.0));
    }
    // 걸린 비탈 위로 불씨가 줄지어 올라 발코니를 가리킨다.
    if c.caught() && c.westward() {
        let low = turn * Quat::from_rotation_z((0..4).find(|&f| up(f) > 0.8).unwrap_or(0) as f32 * FRAC_PI_2);
        for k in 0..6 {
            let p = (k as f32 / 6.0 + time * 0.22).fract();
            let at = c.at + low * v(9.0 - 18.0 * p, -HALF + 0.12, 1.3);
            fx::light(rig.out, Box, at, low, v(1.5, 0.01, 1.5), (warm, 1.1 * (p * PI).sin()), (RUNE, tinted(3, 0, 0.0)));
        }
    }
    // 비탈의 끝이 닿는 발코니와 문루의 등은 함께 켜진다.
    if world.level.group_on(YARD, world.tick) {
        for at in [v(75.5, TERRACE + 0.12, 3.6), v(70.5, TERRACE + 0.12, -4.5)] {
            fx::floor(rig.out, at, 4.6, (warm, 0.5), (3, 0.0));
        }
    }
}

/// 바닥쇠에 어린 빛.
fn heated(out: &mut Vec<Instance>, (at, turn, size): (Vec3, Quat, f32), color: u32, heat: f32) {
    fx::light(out, Box, at + turn * Vec3::Y * 0.09, turn, Vec3::new(4.4, 0.01, 4.4) * size, (hex(color), heat), (RUNE, tinted(3, 0, 0.0)));
}

/// 먼저 찍은 바닥쇠. 짝을 기다리는 동안 테를 따라 찍은 사람의 빛깔로 탄다.
pub(super) fn awaits(out: &mut Vec<Instance>, (at, turn, size): (Vec3, Quat, f32), color: u32, time: f32) {
    heated(out, (at, turn, size), color, 1.6);
    let seed = (at.x * 7.0 + at.z * 3.0) as i32 as u32;
    for k in 0..7 {
        let round = turn * Quat::from_rotation_y(k as f32 * TAU / 7.0) * Vec3::X * 1.15 * size;
        let lick = 0.28 + 0.05 * (time * 9.0 + k as f32 * 2.3).sin();
        fx::sprite(out, at + round + Vec3::Y * 0.3, 1.3 * size, (hex(color), 0.5), (0, 0.0, 0.0));
        fx::missile(out, fx::Style::Tint(hex(color)), at + round + Vec3::Y * 0.2, Vec3::NEG_Y, lick * size, (seed.wrapping_add(k * 37), 0.0));
    }
    devices::motes(out, at, 1.3 * size, hex(color), time, seed, 6);
}

/// 내려찍을 바닥쇠의 빛. 가까이 선 사람에게 위에서 불덩이가 떨어져 박히는 것을 보여 준다.
pub(super) fn beckon(out: &mut Vec<Instance>, world: &World, (at, turn, size): (Vec3, Quat, f32), color: u32, heat: f32, time: f32) {
    heated(out, (at, turn, size), color, heat);
    let seed = (at.x * 7.0 + at.z * 3.0) as i32 as u32;
    let up = (turn * Vec3::Y).y;
    if heat < 0.3 || up < 0.8 || world.players.iter().any(Option::is_some) && !world.players.iter().flatten().any(|p| p.active() && p.pos.distance(at) < 9.0) {
        return;
    }
    let p = (time * 0.5 + at.x * 0.37).fract();
    if p < 0.35 {
        let fall = (p / 0.35).powi(2);
        fx::missile(out, fx::Style::Tint(hex(color)), at + Vec3::Y * (0.2 + 3.0 * (1.0 - fall)), Vec3::NEG_Y, 0.16 * size, (seed, 0.0));
    } else if p < 0.75 {
        let p = (p - 0.35) / 0.4;
        fx::ring(out, at + Vec3::Y * 0.12, 4.6 * size, color, Some(p));
        fx::sparks(out, at + Vec3::Y * 0.1, p * 48.0, (7, 3.2), seed);
    }
}

/// 톱니에 걸렸는지 알리는 등. 쇠테에 물린 유리이고, 걸리면 속에 불이 들어와 위로 핥아 오른다.
pub(super) fn arc_lamp(out: &mut Vec<Instance>, at: Vec3, size: f32, lit: bool, time: f32) {
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    rig.turned(GemBezel, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.5 * size), Vec3::splat(1.3));
    if lit {
        devices::inlay(&mut rig, GemRound, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, 1.0, 0.5) * size, hex(EMBER), 1.0);
        fx::flame(rig.out, at + Vec3::new(0.0, 0.1, 0.35) * size, 1.9 * size, 1.0, (at.x * 5.0) as i32 as u32);
        devices::motes(rig.out, at, 0.8 * size, hex(EMBER), time, (at.x * 3.0) as i32 as u32, 5);
    } else {
        rig.lucent(GemRound, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, 1.0, 0.5) * size, hex(0x4a2814));
    }
}

/// 구르는 벽에 박은 쇠우리 등. `up`은 벽에서 나온 쪽이다.
pub(super) fn caged(out: &mut Vec<Instance>, at: Vec3, up: Vec3, size: f32, color: Vec3) {
    let turn = Quat::from_rotation_arc(Vec3::Y, up);
    out.push(instance(CagedEmber, at, turn, Vec3::splat(size), Vec3::splat(1.3).extend(1.0), PLAIN));
    out.push(instance(Ball, at, turn, Vec3::splat(0.36 * size), color.extend(1.0), GLOW));
}

/// 덩굴을 부르는 고리. 비어 있으면 마른 잎이 말려 들고, 매이면 잎이 멎고 풀빛이 차오른다.
pub(super) fn summon(out: &mut Vec<Instance>, at: Vec3, call: f32, held: bool, time: f32) {
    let earth = hex(forms::color(Some(Element::Earth)));
    let seed = (at.x + at.y * 3.0) as i32 as u32;
    if held {
        return devices::motes(out, at, 1.0, earth, time, seed, 8);
    }
    for k in 0..if call > 0.2 { 6 } else { 0 } {
        let p = (time * 0.45 + k as f32 / 6.0).fract();
        let spin = Quat::from_rotation_z(k as f32 * 2.4 - p * 4.0);
        let spot = at + spin * Vec3::X * (2.3 - 1.5 * p) + Vec3::Z * 0.25;
        out.push(instance(WindLeaf, spot, spin * Quat::from_rotation_x(time * 3.0 + k as f32), Vec3::splat(0.55 * (p * PI).sin()), (hex(0x6f9a48) * 1.4).extend(1.0), PLAIN));
    }
}

/// 덩굴을 맬 고리의 빛. 구르는 동안에는 더 크게 숨 쉰다.
pub(super) fn calls(out: &mut Vec<Instance>, c: &Cradle, world: &World, time: f32) {
    let earth = hex(forms::color(Some(Element::Earth)));
    let tied = world.level.floor.as_ref().and_then(|f| f.spells.vine.as_ref()).filter(|v| v.until > world.tick).map(|v| v.tip);
    for r in c.rings() {
        let at = world.level.anchors[r].pos;
        let held = tied.is_some_and(|tip| tip.distance(at) < 0.1);
        let call = if held { 1.0 } else if c.pawled() { 0.15 } else { 0.42 + if c.speed == 0.0 { 0.10 } else { 0.35 } * (time * 6.0).sin().abs() };
        fx::sprite(out, at + Vec3::Z * 0.2, 3.4, (earth, call), (0, 0.0, 0.0));
        summon(out, at, call, held, time);
    }
}

/// 내려찍은 먼지, 톱니에 물린 불티, 풀려나며 떨어지는 돌가루.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let part = age / 44.0;
    if part >= 1.0 {
        return;
    }
    let run = |long: f32| Some(age / long).filter(|p| *p < 1.0);
    match n {
        SLAM => {
            fx::ring(out, at + Vec3::Y * 0.2, 15.0, EMBER, Some(part));
            // 찍은 사람이 가려지지 않게, 먼지와 돌은 몸에서 비켜난 둘레에서 낮게 퍼져 나간다.
            for k in 0..8 {
                let way = Quat::from_rotation_y(k as f32 * TAU / 8.0) * Vec3::X;
                fx::puff(out, at + way * (2.0 + 3.0 * part.sqrt()) + Vec3::Y * 0.3, 1.6, Vec3::splat(0.36), (seed + k, part));
                fx::rubble(out, at + way * 2.0, age, (2, 0.36), 0x8a8078, seed + k);
            }
        }
        CATCH => {
            fx::sprite(out, at, 6.0 * (1.0 - part), (hex(EMBER), 1.0 - part), (0, 0.0, 0.0));
            fx::sparks(out, at, age, (26, 9.0), seed);
            fx::impact(out, at, 6.0, EMBER, run(18.0), seed);
            fx::rubble(out, at, age, (12, 0.4), 0x8a8078, seed);
        }
        // 널의 끝을 따라 먼지가 터진다.
        DROPPED => {
            let way = Quat::from_rotation_arc(Vec3::X, (at - MID).with_y(0.0).normalize_or(Vec3::X));
            for k in 0..3 {
                let spot = at + way * Vec3::X * (k as f32 - 1.0) * 3.8;
                fx::burst(out, spot, 3.6, 0x8a8078, (seed + k, part));
                fx::rubble(out, spot, age, (8, 0.4), 0x8a8078, seed + k);
            }
            fx::sparks(out, at + Vec3::Y * 0.2, age, (24, 8.0), seed);
            fx::ring(out, at + Vec3::Y * 0.2, 11.0, EMBER, run(34.0));
        }
        // 헛걸린 톱니에서는 어두운 쇳가루만 떨어진다.
        SNAG => fx::rubble(out, at, age, (7, 0.2), 0x5a4a3e, seed),
        LOOSE => {
            for k in 0..9 {
                let side = Vec3::new((random(seed + k) - 0.5) * 22.0, (random(seed + k * 3) - 0.5) * 6.0, 1.8);
                fx::puff(out, at + side - Vec3::Y * 9.0 * part * part, 2.0, Vec3::splat(0.36), (seed + k, part));
            }
        }
        // 살살 밟힌 방은 부스러기만 조금 떨어뜨린다.
        CREAK => fx::rubble(out, at, age, (4, 0.16), 0x8a8078, seed),
        _ => {}
    }
}
