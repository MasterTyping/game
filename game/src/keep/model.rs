//! 방3 "모형 성"의 모습. 자리와 규칙은 `sim::keep::model`, 모형은 `assets/scans/kee_model.py`가 정한다.
//!
//! 모형 성은 같은 모형을 세 번 그린다. 사람이 걷는 큰 것 하나와, 두 탁자에서 기우는 9분의 1 크기의 것 둘이다. 도면실도 아홉 배로 키워 큰 모형을 두른다. 모형 속의 사람에게는 그곳이 거인의 방이다.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::keep::model::{ACROSS, HEART, LEVERS, LOW, PLINTH, SCALE, SLIDE, STUDIES, THUD, away, dozes, looms, out as exit, slider, stop, study, tiny, tread};
use sim::keep::{AXIS, MODEL, turn};
use sim::level::{Level, Switch};

use super::{EMBER, work_lamp};
use crate::devices;
use crate::fx;
use crate::glass::facing;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{HERO, Instance, PLAIN, PRICED};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, WOOD};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (ModTray, "ModTray"),
    (ModWalls, "ModWalls"),
    (ModCords, "ModCords"),
    (ModCentring, "ModCentring"),
    (ModCart, "ModCart"),
    (ModStack, "ModStack"),
    (ModTub, "ModTub"),
    (ModTemplate, "ModTemplate"),
    (ModChisel, "ModChisel"),
    (ModOffcut, "ModOffcut"),
    (ModDish, "ModDish"),
    (ModWhet, "ModWhet"),
    (ModCoal, "ModCoal"),
    (ModCurl0, "ModCurl0"),
    (ModCurl1, "ModCurl1"),
    (ModTower, "ModTower"),
    (ModRim, "ModRim"),
    (ModStand, "ModStand"),
    (ModFloor, "ModFloor"),
    (ModShelf, "ModShelf"),
    (ModDrawing, "ModDrawing"),
    (ModTools, "ModTools"),
    (ModTent, "ModTent"),
    (ModCurtain, "ModCurtain"),
    (ModRuler, "ModRuler"),
    (ModSide, "ModSide"),
];

/// 문을 막은 연장. 차례는 `slider`의 번호와 같다.
const PIECES: [Shape; 5] = [ModCentring, ModCart, ModStack, ModTub, ModTemplate];
/// 성이 가장 크게 기우는 각(라디안).
const LEAN: f32 = 0.085;
/// 저울 마루가 가장 크게 기우는 각(라디안).
const SWAY: f32 = 0.03;
/// 탁자 위의 작은 사람을 제 크기보다 키우는 정도. 거인의 눈높이에서도 사람 꼴이 보인다.
const TINY: f32 = 2.4;
/// `HERO`의 `Instance::form`에서 거인으로 비친 몸의 자리. 셰이더가 멀리서도 윤곽을 굵게 두르지 않아 벽보다 큰 살과 옷으로 보인다.
const GIANT: u32 = 1 << 13;
/// 톱밥과 회의 먼지, 톱밥.
const DUST: u32 = 0xb9a582;
const SAW: u32 = 0xc79a5c;

/// 모형 성의 한 벌을 놓는 틀. 큰 것은 제자리이고 작은 것은 탁자 위에서 기운다.
#[derive(Clone, Copy)]
struct Frame {
    at: Vec3,
    rot: Quat,
    size: f32,
    /// 작은 것은 거인의 눈에 한눈에 읽히게 조금 더 밝다.
    tone: Vec3,
}

const WHOLE: Frame = Frame { at: HEART, rot: Quat::IDENTITY, size: 1.0, tone: Vec3::new(1.25, 1.15, 1.0) };

/// `n`번 탁자에 놓인 작은 성.
fn mini(world: &World, n: usize, t: f32) -> Frame {
    let model = &world.level.floor.as_ref().expect("층 안이다").heart.model;
    let tilt = model.was.lerp(model.tilt, t);
    let rot = Quat::from_scaled_axis(Vec3::Y.cross(Vec3::new(tilt.x, 0.0, tilt.y)) * LEAN);
    Frame { at: STUDIES[n] + Vec3::Y * PLINTH, rot, size: 1.0 / SCALE, tone: Vec3::new(1.05, 0.95, 0.8) }
}

impl Frame {
    /// 큰 성의 자리 `p`가 이 벌에서 보이는 자리.
    fn spot(&self, p: Vec3) -> Vec3 {
        self.at + self.rot * (p - HEART) * self.size
    }

    fn put(&self, out: &mut Vec<Instance>, shape: Shape, at: Vec3, a: f32, size: Vec3) {
        // 작은 성은 거인의 몸과 눈 사이에 들어도 비우지 않는다.
        let form = if self.size < 1.0 { PRICED } else { 0 };
        out.push(Instance { form, ..instance(shape, self.spot(at), self.rot * Quat::from_rotation_y(a), size * self.size, self.tone.extend(1.0), PLAIN) });
    }
}

/// 성에서 움직이지 않는 것.
fn castle(out: &mut Vec<Instance>, f: &Frame) {
    for shape in [ModTray, ModWalls, ModCords] {
        f.put(out, shape, HEART, 0.0, Vec3::ONE);
    }
    f.put(out, ModTower, HEART + Vec3::new(12.0, 0.0, 22.2), 0.0, Vec3::ONE);
    for ((at, size), (shape, own, a)) in LOW.into_iter().zip([(ModChisel, 7.0, 0.0), (ModChisel, 7.0, PI), (ModOffcut, 3.0, 0.1), (ModDish, 5.0, 0.6), (ModWhet, 6.0, 0.0), (ModCoal, 1.8, 0.0), (ModWhet, 6.0, PI)]) {
        let at = HEART + Vec3::new(at.x - sim::heart::layout::MEMORY - 61.0, 0.0, at.z);
        f.put(out, shape, at, a, Vec3::new(size.x / own, 1.0, 1.0));
    }
    // 벽 밑에 쌓인 대팻밥. 길에서는 비켜 있다.
    for (n, [x, z]) in CURLS.into_iter().enumerate() {
        for k in 0..3 {
            let luck = |i: u32| random((n * 13 + k * 5) as u32 + i);
            let at = AXIS[MODEL] + Vec3::new(x + 1.5 * (luck(0) - 0.5), 0.0, z + 1.5 * (luck(1) - 0.5));
            f.put(out, if luck(2) < 0.5 { ModCurl0 } else { ModCurl1 }, at, luck(3) * 6.3, Vec3::splat(0.7 + 0.7 * luck(4)));
        }
    }
}

/// 대팻밥이 쌓인 자리. 방의 서쪽 끝에서 잰 x와 z다.
const CURLS: [[f32; 2]; 9] = [[36.0, 15.8], [47.0, -15.6], [35.8, -10.6], [54.2, 15.6], [67.8, 14.4], [54.0, -15.8], [72.2, -15.8], [85.6, -14.8], [71.8, 9.6]];

/// 도면실 한 벌: 바닥과 받침, `gap`(각과 반각)에 문이 난 둥근 벽, 천막.
fn room(out: &mut Vec<Instance>, at: Vec3, size: f32, gap: [f32; 2]) {
    let whole = Vec3::splat(size);
    for shape in [ModFloor, ModStand, ModTent] {
        put(out, shape, at, Quat::IDENTITY, whole);
    }
    let wide = (360.0 - 2.0 * gap[1]) / 17.0;
    for k in 0..17 {
        let a = gap[0] + gap[1] + wide * (k as f32 + 0.5);
        // 북쪽 문의 곁에는 선반을 두지 않는다.
        let north = (a.rem_euclid(360.0) - 90.0).abs() < 24.0;
        let shape = if north { ModDrawing } else { [ModShelf, ModDrawing, ModShelf, ModTools, ModShelf][k % 5] };
        put(out, shape, at, turn(a), whole);
    }
    for s in if gap[1] > 0.0 { &[-1.0, 1.0][..] } else { &[] } {
        put(out, ModCurtain, at + turn(gap[0] + s * (gap[1] + 2.2)) * Vec3::X * 13.6 * size, turn(40.0 * s), whole * Vec3::new(0.8, 1.0, 0.8));
    }
}

/// 도면실마다 모형 쪽으로 트인 데의 각과 반각.
const GAPS: [[f32; 2]; 2] = [[0.0, 10.4], [218.6, 13.4]];

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>, _: &Level) {
    for (mid, gap) in STUDIES.into_iter().zip(GAPS) {
        room(out, mid, 1.0, gap);
    }
    castle(out, &WHOLE);
    // 두 문턱길. 바닥은 모형 쪽으로 갈수록 눈금이 촘촘해지는 자다.
    for ([low, high], z, flip) in [([28.4, 33.9], 0.0, 0.0), ([94.3, 100.8], 8.5, PI), ([88.0, 94.5], 8.5, PI)] {
        let (mid, long) = (AXIS[MODEL] + Vec3::new((low + high) / 2.0, 0.0, z), (high - low) / 5.1);
        put(out, ModRuler, mid - Vec3::Y * 0.012, Quat::from_rotation_y(flip), Vec3::new(long, 1.0, 1.0));
        for s in [-1.0, 1.0] {
            put(out, ModSide, mid + Vec3::Z * s * 2.1, Quat::from_rotation_y(flip), Vec3::new(long, 1.0, 1.0));
        }
    }
    // 나가는 쪽을 가리키는 작업등. 탁자 위의 작은 성에도 같은 자리에 켜져 있다.
    work_lamp(out, goal(), Vec3::NEG_X);
}

/// 동쪽 문의 문설주에 걸린 작업등.
fn goal() -> Vec3 {
    HEART + Vec3::new(26.6, 3.5, 10.6)
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let frames = [WHOLE, mini(world, 0, t), mini(world, 1, t)];
    for (n, f) in frames.iter().enumerate() {
        if n > 0 {
            castle(out, f);
            let lamp = f.spot(goal() + Vec3::new(-0.95, -0.58, 0.0));
            work_lamp_small(out, lamp, time);
        }
        for k in 0..5 {
            let (at, way, _) = slider(k);
            f.put(out, PIECES[k], at + way * away(floor, k), if way.x == 0.0 { FRAC_PI_2 } else { 0.0 }, Vec3::ONE);
        }
    }
    // 거인의 저울 마루는 모형과 한 저울이다. 밟은 쪽이 내려앉고, 밑의 쇠 지렛대가 모형을 따라 기울인다.
    for (mid, f) in STUDIES.into_iter().zip(&frames[1..]) {
        let sway = Quat::IDENTITY.slerp(f.rot, SWAY / LEAN);
        (0..12).for_each(|k| put(out, ModRim, mid + Vec3::Y * 0.03, sway * turn(30.0 * k as f32), Vec3::ONE));
    }
    slides(out, world);
    marks(out, world, &frames, time);
    // 다 건너면 오르는 창살과, 그것을 끄는 사슬과 돌 추
    let (sill, inward) = exit();
    let up = floor_gate(world);
    let rot = facing(inward);
    let foot = sill + inward * 0.3;
    put(out, KeeGrate, foot + Vec3::Y * 4.4 * up, rot, Vec3::ONE);
    for s in [-1.0, 1.0] {
        let top = foot + rot * Vec3::new(s * 1.4, 9.4, 0.0);
        devices::cord(out, CordChain, foot + rot * Vec3::new(s * 1.4, 4.9 + 4.4 * up, 0.0), top, 1.2);
        let weight = foot + rot * Vec3::new(s * 3.3, 6.2 - 4.4 * up, 0.35);
        devices::cord(out, CordChain, weight + Vec3::Y * 0.4, weight.with_y(top.y), 1.2);
        crate::glass::beam(out, top - rot * Vec3::X * 0.3, foot + rot * Vec3::new(s * 3.6, 9.4, 0.2), 1.1);
        put(out, KeeCurb0, weight - Vec3::Y * 0.6, rot, Vec3::new(0.6, 1.0, 0.9));
    }
}

fn work_lamp_small(out: &mut Vec<Instance>, at: Vec3, time: f32) {
    let breath = 1.0 + 0.06 * (time * 3.0).sin();
    for (size, strength) in [(0.75, 0.5), (0.2, 1.0)] {
        fx::sprite(out, at, size * breath, (hex(EMBER), strength), (0, 0.0, 0.0));
    }
}

/// 나가는 창살이 오른 정도.
fn floor_gate(world: &World) -> f32 {
    world.level.gates.iter().find(|g| g.group == ACROSS).map_or(0.0, |g| ((world.level.blocks[g.block].center.y - g.closed.y) / (g.open.y - g.closed.y)).clamp(0.0, 1.0))
}

/// 레일을 타는 연장의 앞뒤에서 이는 먼지와, 기운 쪽으로 구르는 톱밥.
fn slides(out: &mut Vec<Instance>, world: &World) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    for k in 0..5 {
        let v = away(floor, k);
        if v == 0.0 || v == 1.0 {
            continue;
        }
        let (at, way, _) = slider(k);
        let (at, dir) = (at + way * v, way.normalize() * if floor.heart.model.is_away(k) { 1.0 } else { -1.0 });
        for n in 0..5u32 {
            let part = ((world.tick + n * 7) % 34) as f32 / 34.0;
            let side = dir.cross(Vec3::Y) * (random(n * 17) - 0.5) * 1.8;
            fx::puff(out, at - dir * (2.4 + part * 1.4) + side + Vec3::Y * (0.2 + 0.6 * part), 1.1, hex(DUST) * 0.5, (n * 9, part));
        }
    }
}

/// 무게를 실을 자리. 지금 막힌 문을 여는 데에만 옅은 빛이 숨 쉰다. 거인에게는 탁자의 테에, 혼자거나 짝이 자리를 비워 제 힘으로 건너야 하는 사람에게는 모형의 바닥에 뜬다.
fn marks(out: &mut Vec<Instance>, world: &World, frames: &[Frame], time: f32) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let pulse = 0.55 + 0.25 * (time * 3.0).sin();
    for (i, p) in world.players.iter().enumerate() {
        let Some(p) = p.as_ref().filter(|p| p.active() && tiny(p.pos)) else { continue };
        let Some(k) = stop(p.pos).filter(|&k| away(floor, k) < 0.9) else { continue };
        let mate = world.players[1 - i].as_ref().and_then(|m| study(m.pos)).filter(|_| !dozes(world, 1 - i));
        let (at, wide) = match mate {
            Some(n) => (tread(n, k), 1.6),
            None => (HEART + LEVERS[k], 3.0),
        };
        for side in [-1.0, 1.0] {
            let size = Vec3::new(-side * wide * 0.62, wide * 0.62, 0.6);
            out.push(instance(Footmark, at + Vec3::new(side * 0.13 * wide, 0.05, side * 0.05 * wide), Quat::from_rotation_x(-FRAC_PI_2), size, Vec3::new(0.22, 0.13, 0.07).extend(1.0), PLAIN));
        }
        fx::floor(out, at + Vec3::Y * 0.06, wide, (hex(EMBER), pulse), (3, 0.0));
        // 막힌 물건이 비킬 쪽을 따라 톱밥이 흐른다. 탁자의 작은 성에서도 같다.
        let (from, way, _) = slider(k);
        for n in 0..6 {
            let part = (time * 0.45 + n as f32 / 6.0).fract();
            let at = from + way * part + way.normalize() * 2.4 + Vec3::Y * 0.12;
            // 작은 성에서는 멀리서도 보이게 크기만큼 줄이지 않는다.
            frames.iter().for_each(|f| fx::sprite(out, f.spot(at), 0.35 * f.size.sqrt(), (hex(SAW), 0.7 * (part * PI).sin()), (0, 0.0, 0.0)));
        }
    }
}

/// `n`번 탁자 곁의 `at`에 선 사람을 거인으로 그려도 되는지. 문 곁에 섰거나 테의 동쪽과 서쪽 끝에 선 거인은 두 도면실의 천막에 묻힌다.
fn towers(n: usize, at: Vec3) -> bool {
    let tall = looms(n, at, HEART).0;
    (at - STUDIES[n]).with_y(0.0).length() < 7.6 && STUDIES.iter().all(|s| (tall - *s).with_y(0.0).length() > 16.5)
}

/// `out[first..]`에 그린 `at`의 사람을 다른 크기로 한 번 더 그린다. 탁자의 테를 밟은 사람은 모형을 굽어보는 거인으로, 모형 속의 사람은 탁자 위의 작은 사람으로.
pub fn echo(out: &mut Vec<Instance>, first: usize, world: &World, at: Vec3) {
    if world.place() != sim::castle::Place::Keep || world.room() != Some(MODEL) {
        return;
    }
    let foot = at.with_y(0.0);
    let last = out.len();
    let copy = |out: &mut Vec<Instance>, to: Vec3, rot: Quat, size: f32, mark: u32| {
        let to = Mat4::from_scale_rotation_translation(Vec3::splat(size), rot, to) * Mat4::from_translation(-foot);
        for n in first..last {
            let part = out[n];
            out.push(Instance { model: to * part.model, form: part.form | if part.material == HERO { mark } else { 0 }, ..part });
        }
    };
    if let Some(n) = study(at) {
        if let Some(p) = world.players.iter().flatten().find(|p| tiny(p.pos)).filter(|_| towers(n, at)) {
            let (to, size) = looms(n, foot, p.pos);
            copy(out, to, Quat::IDENTITY, size, GIANT);
        }
    } else if tiny(at) {
        for n in 0..2 {
            let f = mini(world, n, 1.0);
            copy(out, f.spot(foot), f.rot, f.size * TINY, 0);
            // 작은 사람은 제 등불의 빛으로 찾는다.
            fx::sprite(out, f.spot(at) + Vec3::Y * 0.04, 1.3, (hex(0xffb35a), 0.55), (0, 0.0, 0.0));
        }
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(_: &mut Vec<Instance>, _: &World, _: &Switch, _: Option<f32>, _: f32) {}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, _: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    mood.low *= Vec3::new(2.7, 2.35, 1.9);
    mood.high *= Vec3::new(2.5, 2.2, 1.8);
    // 탁자마다 천막의 들보에 걸린 큰 등
    for (n, mid) in STUDIES.into_iter().enumerate() {
        glows.push(Lamp { at: mid + Vec3::new(1.5, 7.5, 2.0), radius: 20.0, color: hex(0xffc58a) * 40.0, seed: n as f32 });
        glows.push(Lamp { at: mid + Vec3::new(-0.6, 3.4, 2.4), radius: 8.0, color: hex(0xffd2a0) * 12.0, seed: 2.0 + n as f32 });
    }
    glows.push(Lamp { at: goal() + Vec3::new(-1.4, 0.2, 0.0), radius: 15.0, color: hex(EMBER) * 20.0, seed: 4.0 });
    // 모형 속은 거인의 방의 등과, 거인이 허리에 찬 등이 비춘다. 거인이 돌면 빛도 따라 돈다.
    glows.push(Lamp { at: HEART + Vec3::new(-6.0, 30.0, 10.0), radius: 80.0, color: hex(0xffc58a) * 1300.0, seed: 5.0 });
    for at in world.players.iter().flatten().map(|p| p.pos).chain(world.shade().map(|s| s.feet)) {
        if let Some(n) = study(at).filter(|&n| towers(n, at)) {
            glows.push(Lamp { at: looms(n, at, HEART).0 + Vec3::Y * 12.0, radius: 70.0, color: hex(0xffd9a0) * 420.0, seed: 6.0 });
        }
    }
}

/// 방의 구역 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다. 모형을 두른 거인의 도면실이다.
pub fn beyond(out: &mut Vec<Instance>) {
    let foot = HEART - Vec3::Y * PLINTH * SCALE;
    room(out, foot, SCALE, [0.0; 2]);
    (0..12).for_each(|k| put(out, ModRim, foot, turn(30.0 * k as f32), Vec3::splat(SCALE)));
}

/// `Event::Cue(8 * 3 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 연장이 멈춤 쇠에 부딪친다. 성 전체가 한 번 운다.
    (0.55, &[Note::new(&TAIKO, 0.0, 0.34, 88.0, 46.0, 0.9), Note::new(&WOOD, 0.01, 0.16, 180.0, 120.0, 0.7), Note::new(&IRON, 0.03, 0.22, 300.0, 270.0, 0.4)]),
    // 쇠 신이 레일을 긁으며 구른다.
    (0.45, &[Note::new(&HISS, 0.0, 0.62, 420.0, 300.0, 0.5), Note::new(&IRON, 0.0, 0.50, 190.0, 165.0, 0.5), Note::new(&WOOD, 0.08, 0.14, 130.0, 150.0, 0.5), Note::new(&WOOD, 0.34, 0.14, 140.0, 120.0, 0.5)]),
    // 저울 마루가 무게를 받아 삐걱인다.
    (0.40, &[Note::new(&WOOD, 0.0, 0.30, 110.0, 165.0, 0.8), Note::new(&WOOD, 0.22, 0.26, 170.0, 125.0, 0.6), Note::new(&IRON, 0.05, 0.30, 240.0, 225.0, 0.2)]),
    // 거인의 발소리가 바닥 밑에서 우르르 울린다.
    (0.45, &[Note::new(&TAIKO, 0.0, 0.50, 58.0, 34.0, 1.0), Note::new(&HISS, 0.05, 0.45, 160.0, 90.0, 0.3)]),
    // 창살이 사슬에 끌려 오른다.
    (0.45, &[Note::new(&IRON, 0.0, 0.08, 470.0, 450.0, 0.5), Note::new(&IRON, 0.14, 0.08, 490.0, 470.0, 0.5), Note::new(&IRON, 0.28, 0.08, 480.0, 460.0, 0.5), Note::new(&IRON, 0.42, 0.08, 500.0, 480.0, 0.5), Note::new(&TAIKO, 0.55, 0.26, 100.0, 60.0, 0.8)]),
    super::QUIET,
    super::QUIET,
    super::QUIET,
];

/// `Event::Cue(8 * 3 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let part = age / 46.0;
    if part >= 1.0 {
        return;
    }
    match n + THUD {
        THUD => {
            for k in 0..7u32 {
                let a = k as f32 * 0.9 + random(seed + k);
                fx::puff(out, at + Vec3::new(a.cos(), 0.1 - 0.8 * (1.0 - part), a.sin()) * (1.0 + 1.8 * part), 1.5, hex(DUST) * 0.55, (seed + k, part));
            }
            fx::rubble(out, at, age, (8, 0.06), SAW, seed);
        }
        SLIDE => fx::rubble(out, at - Vec3::Y * 0.8, age, (6, 0.05), SAW, seed),
        // 저울대에서 먼지가 떨어진다.
        26 => (0..4u32).for_each(|k| {
            let a = k as f32 * 1.6 + 0.4;
            fx::puff(out, at + Vec3::new(a.cos() * 2.6, -0.2 * part, a.sin() * 2.0), 0.5, hex(DUST) * 0.4, (seed + k, part));
        }),
        // 거인이 디딘 데서 바닥의 먼지가 크게 밀려난다.
        27 => (0..6u32).for_each(|k| {
            let a = k as f32 * 1.05 + random(seed + k);
            fx::puff(out, at + Vec3::new(a.cos(), 0.12, a.sin()) * (4.0 + 7.0 * part), 7.0, hex(DUST) * 0.35, (seed + k, part));
        }),
        _ => fx::rubble(out, at, age, (12, 0.07), DUST, seed),
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 이 방의 바닥은 방마다 한 장이라, 아래의 시험이 따로 잰다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use sim::keep::model::{LINES, grown, ROUND, TRAY_HALF, TREADS};

    /// 길의 어디나 도면실의 둥근 바닥이나 자, 모형의 판 위다.
    #[test]
    fn the_road_lies_on_the_three_floors() {
        let mut out = vec![];
        decor(&mut out, &Level::of(sim::castle::Place::Keep));
        let has = |shape: Shape, half: Vec2, p: Vec3, round: bool| out.iter().filter(|i| i.shape == shape as u32).any(|i| {
            let at = i.model.inverse().transform_point3(p);
            at.y.abs() < 0.1 && if round { at.length() < half.x } else { at.x.abs() < half.x && at.z.abs() < half.y }
        });
        for p in &LINES[0][0] {
            let on = has(ModFloor, Vec2::splat(ROUND + 0.2), *p, true) || has(ModRuler, Vec2::new(2.56, 1.8), *p, false) || has(ModTray, TRAY_HALF + 0.35, *p, false);
            assert!(on, "{}", *p - AXIS[MODEL]);
        }
    }

    /// 탁자 위의 작은 사람과 물건은 큰 것과 같은 자리에 있고, 거인은 제가 밟은 쪽에 선다.
    #[test]
    fn both_sizes_agree() {
        let f = Frame { at: STUDIES[0] + Vec3::Y * PLINTH, rot: Quat::IDENTITY, size: 1.0 / SCALE, tone: Vec3::ONE };
        for k in 0..5 {
            let (at, ..) = slider(k);
            assert!(grown(0, f.spot(at)).distance(at) < 0.01, "{k}");
            let off = grown(1, tread(1, k)) - HEART;
            assert!(Vec2::new(off.x, off.z).normalize().distance(TREADS[k].normalize()) < 0.01 && off.y < 0.0);
        }
    }
}
