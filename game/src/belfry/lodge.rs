//! 방4 "당직 숙소"의 모습. 자리와 규칙은 `sim::belfry::lodge`, 모형은 `assets/scans/bel_lodge.py`가 정한다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::belfry::lodge::{BARS, BEDS, BRASS, ENDS, FLOOR, Figure, LIFT, LOCKERS, RAIL, SIDES, STOVE, TALL, UP, hauls, pad, stack, stand};
#[cfg(test)]
use sim::belfry::{SHAFT, polar};
use sim::belfry::{DRUM, LODGE, PEAL, WALL, spot, turn};
use sim::castle::Place;
use sim::folk::Who;

use super::beam;
use crate::anim::Cast;
use crate::folk::{kit, read};
use crate::hall::Lamp;
use crate::models::{hex, instance, random, shadow};
use crate::puppet::Stage;
use crate::render::{CAST, GLOW, Instance, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, WOOD};
use crate::{dangmok, devices, fx, worn};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[
    (LodUpper, "LodUpper"),
    (LodLadder, "LodLadder"),
    (LodFoot, "LodFoot"),
    (LodBedUsed, "LodBedUsed"),
    (LodBedMade, "LodBedMade"),
    (LodSplints, "LodSplints"),
    (LodChair, "LodChair"),
    (LodStove, "LodStove"),
    (LodLocker, "LodLocker"),
    (LodShelf, "LodShelf"),
    (LodWindow, "LodWindow"),
    (LodCage, "LodCage"),
    (LodGrate, "LodGrate"),
    (LodGate, "LodGate"),
    (LodPost, "LodPost"),
    (LodPad, "LodPad"),
    (LodRim, "LodRim"),
    (LodTray, "LodTray"),
    (LodRopes, "LodRopes"),
];

/// 흰 천과 갓 깎은 나무가 든 모형은 `bel_lodge.py`가 이만큼 어둡게 적었다.
const BRIGHT: f32 = 2.4;
/// 침상 사이의 창: 각과 턱의 높이.
const WINDOWS: [[f32; 2]; 4] = [[120.5, FLOOR + 1.75], [-120.5, FLOOR + 1.75], [75.0, FLOOR + 2.2], [-75.0, FLOOR + 2.2]];
/// 놋쇠 자리의 위에서 윗마루의 들보에 매단 등과, 문의 두 옆에 건 등의 고리(반지름, 각, 높이).
const HOOKS: [[f32; 3]; 4] = [[17.7, 151.0, UP - 0.36], [17.7, -151.0, UP - 0.36], [20.0, 174.6, UP + 3.55], [20.0, -174.6, UP + 3.55]];
/// 사슬을 넘기는 기둥의 반지름과 그 도르래, 문의 도르래의 높이.
const POST: f32 = 20.65;
const SHEAVE: [f32; 2] = [20.33, 6.65];
const HEAD: [f32; 2] = [18.75, 6.82];
/// 당목의 놋쇠가 되풀이하는 틱.
const LOOP: f32 = 300.0;

/// 움직이지 않는 것.
pub fn decor(_: &mut Vec<Instance>) {}

/// 매단 등. `hook`이 고리다.
fn lantern(out: &mut Vec<Instance>, hook: Vec3, a: f32) {
    put(out, LampRound, hook, turn(a), Vec3::splat(3.4));
    out.push(instance(LampRoundPane, hook, turn(a), Vec3::splat(3.4), (hex(0xffb060) * 1.8).extend(1.0), GLOW));
}

/// 살림. 숙소의 마루가 보이는 방에만 놓는다.
fn home(out: &mut Vec<Instance>, room: usize) {
    let mut lit = |shape: Shape, at: Vec3, rot: Quat| out.push(instance(shape, at, rot, Vec3::ONE, Vec3::splat(BRIGHT).extend(1.0), PLAIN));
    let axis = spot(room, 0.0, 0.0, FLOOR);
    for side in SIDES {
        for (n, a) in BEDS.into_iter().enumerate() {
            lit(if n == 0 { LodBedMade } else { LodBedUsed }, axis, turn(side * a));
        }
        // 해마다 한 벌씩, 갠 침상의 머리맡에 쌓였다.
        lit(LodSplints, spot(room, 19.9, side * (BEDS[0] + 3.4), FLOOR), turn(side * BEDS[0] + 90.0));
    }
    lit(LodChair, spot(room, 19.0, 122.6, FLOOR), turn(122.6 - 74.0));
    put(out, LodStove, spot(room, STOVE[0], STOVE[1], FLOOR), turn(STOVE[1]), Vec3::ONE);
    put(out, LodShelf, spot(room, WALL - 0.02, 34.0, FLOOR + 1.65), turn(34.0), Vec3::ONE);
    // 당목의 놋쇠가 내려다보는 난간. 가운데의 아랫대 하나는 빠지고 없다.
    let rail = |a: f32, y: f32| spot(room, RAIL[0], a, FLOOR + y);
    for k in 0..5 {
        let a = RAIL[1] * (k as f32 / 2.0 - 1.0);
        beam(out, rail(a, -0.3), rail(a, RAIL[2]), 0.5);
        if k < 4 {
            let next = a + RAIL[1] / 2.0;
            beam(out, rail(a - 0.4, RAIL[2] - 0.05), rail(next + 0.4, RAIL[2] - 0.05 + 0.03 * (k % 2) as f32), 0.42);
            if k != 2 {
                beam(out, rail(a, 0.52), rail(next, 0.48), 0.32);
            }
        }
    }
    for [r, a] in LOCKERS {
        put(out, LodLocker, spot(room, r, a, FLOOR), turn(a), Vec3::ONE);
    }
}

/// 이 방의 길과 장치가 멎은 모습. 탑의 다섯 방(`room`)에 저마다 한 번씩 그려, 이웃 방에서도 보인다. 제 방에서 움직이는 것은 `room`이 제 방이면 빼고 `scene`에서 그린다.
pub fn still(out: &mut Vec<Instance>, room: usize) {
    if (DRUM..=PEAL).contains(&room) {
        home(out, room);
    }
    let up = spot(room, 0.0, 0.0, UP);
    for (k, side) in SIDES.into_iter().enumerate() {
        put(out, LodUpper, up, turn(side * (ENDS[0] + ENDS[1]) / 2.0), Vec3::ONE);
        let foot = stand(k) - sim::belfry::AXIS[LODGE] + sim::belfry::AXIS[room];
        let [_, a] = sim::belfry::polar(room, foot);
        put(out, LodFoot, foot, turn(a), Vec3::ONE);
        // 놋쇠가 집어 드는 빈 쟁반이 자리 곁에 쌓여 있다.
        let (at, rot) = stack(k);
        for n in 0..3 {
            let slip = Quat::from_rotation_y(0.16 * (random(n * 5 + k as u32 + 1400) - 0.5));
            let tray = instance(LodTray, at - sim::belfry::AXIS[LODGE] + sim::belfry::AXIS[room] + Vec3::Y * (0.21 + 0.155 * n as f32), rot * slip, Vec3::ONE, Vec3::splat(0.62).extend(1.0), PLAIN);
            out.push(Instance { form: crate::render::SCAN, ..tray });
        }
        // 부러져 떨어진 사다리는 벽 밑에 누워 있다.
        put(out, LodLadder, spot(room, 19.9, side * 153.0, FLOOR), turn(side * 153.0 + 6.0 * side), Vec3::ONE);
        let pad = pad(k) - sim::belfry::AXIS[LODGE] + sim::belfry::AXIS[room];
        let [_, a] = sim::belfry::polar(room, pad);
        put(out, LodRim, pad, turn(a), Vec3::ONE);
        put(out, LodPost, spot(room, POST, a, UP), turn(a), Vec3::ONE);
    }
    // 종 방에서는 갓 닿은 사람을 보는 눈이 문 옆의 등에 닿으므로 그 둘은 걸지 않는다.
    for [r, a, y] in HOOKS.into_iter().filter(|h| room != PEAL || h[2] < UP) {
        lantern(out, spot(room, r, a, y), a);
        if y > UP {
            beam(out, spot(room, WALL + 0.2, a, y + 0.05), spot(room, r - 0.1, a, y + 0.05), 0.2);
        }
    }
    for (k, [a, y]) in WINDOWS.into_iter().enumerate() {
        put(out, LodWindow, spot(room, 0.0, 0.0, y), turn(a), Vec3::ONE);
        let at = |z: f32, up: f32| spot(room, 20.93, a, y + up) + turn(a) * Vec3::Z * z;
        for n in 0..12u32 {
            // 칸마다 때가 낀 만큼 다르게 밝다.
            let light = 0.5 + 0.55 * random(n * 7 + k as u32 * 31 + 1301);
            // 위의 여덟은 홍예를 따라 키가 다르다. 모서리는 돌틀 뒤에 숨는다.
            let (z, low, top, wide) = if n < 4 { (n as f32 * 0.31 - 0.465, 0.01, 1.03, 0.305) } else { let z = (n - 4) as f32 * 0.155 - 0.5425; (z, 1.03, 1.55 + (0.62f32 * 0.62 - z * z).sqrt(), 0.156) };
            out.push(instance(Box, at(z, (low + top) / 2.0), turn(a), Vec3::new(0.02, top - low, wide), (hex(0xa9bccb) * light).extend(1.0), GLOW));
        }
    }
    put(out, LodCage, up, turn(180.0), Vec3::ONE);
    put(out, LodRopes, up, turn(180.0), Vec3::ONE);
    out.last_mut().expect("방금 넣었다").color *= Vec3::splat(BRIGHT).extend(1.0);
    // 종탑으로 나온 사람에게는 우리가 다 열려 있다.
    let open = if room == PEAL { TALL } else { 0.0 };
    put(out, LodGrate, up + Vec3::Y * open, turn(180.0), Vec3::ONE);
    if room != LODGE {
        machine(out, room, [if room == PEAL { LIFT } else { 0.0 }; 2], [0.0; 2], false);
    }
}

/// 두 문과 두 발판과 그 사이의 사슬. 발판이 잠기면 사슬이 기둥을 타고 올라, 우리를 가로질러 건너편 문을 든다. 혼자면 곁의 문에 걸려 있다.
fn machine(out: &mut Vec<Instance>, room: usize, lift: [f32; 2], sunk: [f32; 2], solo: bool) {
    for (k, side) in SIDES.into_iter().enumerate() {
        put(out, LodGate, spot(room, 0.0, 0.0, UP + lift[k]), turn(side * BARS), Vec3::ONE);
        let at = pad(k) - sim::belfry::AXIS[LODGE] + sim::belfry::AXIS[room];
        let [_, a] = sim::belfry::polar(room, at);
        put(out, LodPad, at - Vec3::Y * 0.075 * sunk[k], turn(a), Vec3::ONE);
        // 오른쪽의 사슬은 도르래의 위로, 왼쪽의 것은 밑으로 지나 둘이 엉켜 보이지 않는다.
        let over = Vec3::Y * 0.24 * side;
        let gate = hauls(solo, k);
        let bars = SIDES[gate] * BARS;
        let (near, far) = (spot(room, SHEAVE[0], a, UP + SHEAVE[1]), spot(room, HEAD[0], bars, UP + HEAD[1]));
        let first = out.len();
        devices::cord(out, CordChain, spot(room, SHEAVE[0], a, UP + 0.02), near, 1.5);
        devices::cord(out, CordChain, near + over, far + over, 1.5);
        devices::cord(out, CordChain, spot(room, HEAD[0], bars, UP + TALL + 0.1 + lift[gate]), far, 1.5);
        // 둘레의 쇠처럼 녹슬었다.
        out[first..].iter_mut().for_each(|i| i.color *= Vec3::new(1.15, 0.72, 0.44).extend(1.0));
        let across = (far - near).with_y(0.0);
        let facing = Quat::from_rotation_y((-across.z).atan2(across.x));
        for at in [near, far] {
            put(out, BelWheel, at, facing * Quat::from_rotation_z(-lift[gate] / 0.24), Vec3::splat(0.24));
        }
    }
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(floor) = &world.level.floor else { return };
    let works = &floor.belfry.lodge;
    machine(out, LODGE, works.gates.map(|n| floor.sets.get(n).map_or(0.0, |s| LIFT * (s.was + (s.value - s.was) * t))), works.sunk, world.solo());
    // 난로의 불과, 연통 틈의 연기
    let mouth = spot(LODGE, STOVE[0], STOVE[1], FLOOR) + turn(STOVE[1]) * Vec3::new(0.30, 0.44, 0.0);
    (0..3).for_each(|k| worn::fire(out, mouth + turn(STOVE[1]) * Vec3::Z * (0.10 * k as f32 - 0.10), 0.30, 1.0, time, 301 + k * 11));
    // 창으로 드는 빛에 뜬 먼지
    for k in 0..40u32 {
        let luck = |n: u32| random(k * 17 + n + 21300);
        let [a, y] = WINDOWS[(k % 2) as usize];
        let life = (time * 0.05 * (0.6 + luck(0)) + luck(1)).fract();
        let deep = 3.2 * luck(2);
        let at = spot(LODGE, WALL - 0.4 - deep, a + 5.0 * (luck(3) - 0.5), y + 1.6 * luck(4) - 0.45 * deep + 0.3 * life);
        fx::sprite(out, at, 0.035, (hex(0xdde6ea), 0.55 * (life * PI).sin()), (0, 0.0, 0.0));
    }
    // 아직 빈 자리는 바닥에 빛이 어린다. 놋쇠가 서면 꺼진다.
    let empty = |at: Vec3| works.figures.iter().flatten().all(|f| f.last().distance(at) > 1.6);
    let glow = 0.5 + 0.2 * (time * 2.2).sin();
    let near = |at: Vec3| world.players.iter().flatten().any(|p| p.pos.distance(at) < 14.0);
    for at in [stand(0), stand(1), pad(0) + Vec3::Y * 0.09, pad(1) + Vec3::Y * 0.09] {
        if empty(at) && near(at) {
            fx::floor(out, at + Vec3::Y * 0.05, 2.5, (hex(0xffb45c), glow), (0, 0.0));
        }
    }
    // 적는 동안 몸에서 놋쇠 가루가 인다.
    for (i, notes) in works.notes.iter().enumerate() {
        let (Some(_), Some(p)) = (notes, &world.players[i]) else { continue };
        for k in 0..14u32 {
            let life = (time * 1.4 + random(k + 97)).fract();
            let way = Quat::from_rotation_y(TAU * random(k + 31) + time) * Vec3::X * (0.75 - 0.4 * life);
            fx::sprite(out, p.prev_pos.lerp(p.pos, t) + way + Vec3::Y * (1.5 * life - 0.5), 0.07, (hex(0xffc060), 1.0 - life), (0, 0.0, 0.0));
        }
    }
}

/// 매단 등의 빛. 화면이 가까운 열 개만 켜므로 놋쇠 자리와 문에 하나씩만 둔다.
pub fn lights(world: &World) -> impl Iterator<Item = Lamp> {
    let here = world.place() == Place::Belfry && world.room() == Some(LODGE);
    let all = [(16.0, 152.0, UP - 2.2, 14.0, 52.0), (16.0, -152.0, UP - 2.2, 14.0, 52.0), (18.6, 180.0, UP + 3.0, 14.0, 40.0)];
    all.into_iter().filter(move |_| here).map(|(r, a, y, radius, power)| {
        let at = spot(LODGE, r, a, y);
        Lamp { at, radius, color: Vec3::new(1.0, 0.68, 0.36) * power, seed: at.x + at.z }
    })
}

/// 난간 너머로 숙여 빈 통을 내려다보는 자세와, 세는 손을 쥔 자세.
const BOW: &str = concat!(include_str!("../../assets/folk/dangmok-count.txt"), "Spine -7.0 0.0 0.0\nChest -8.0 0.0 0.0\nNeck -10.0 -4.0 0.0\nHead -14.0 -8.0 0.0\nArmL -26.0 0.0 0.0\nClavL -26.0 0.0 0.0");
const FIST: &str = concat!(include_str!("../../assets/folk/dangmok-count.txt"), "Neck -8.0 -4.0 0.0\nHead -10.0 -8.0 0.0\nFingL 0.0 0.0 55.0\nCurlL 0.0 0.0 75.0");

/// 당목의 손짓이 `beat`틱째에 있는 자세. 손바닥으로 밑을 두 번 누르고, 손을 들어 넷을 꼽고 멎었다가, 다시 밑을 본다.
fn gesture(beat: f32) -> crate::puppet::Pose {
    static MADE: LazyLock<[crate::puppet::Pose; 2]> = LazyLock::new(|| [BOW, FIST].map(|text| read(&kit(Who::Dangmok).bones, text, |joint, by| Some((joint.to_owned(), by)))));
    let ([bow, fist], [count, down]) = (&*MADE, ["count", "down"].map(dangmok::stance));
    let ease = |from: f32, long: f32| { let x = ((beat - from) / long).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let press = (ease(8.0, 14.0) - ease(30.0, 12.0)) + (ease(46.0, 14.0) - ease(70.0, 16.0));
    // 넷을 셀 때마다 손을 폈다 쥔다.
    let open: f32 = (0..4).map(|k| ease(104.0 + 26.0 * k as f32, 8.0) - ease(118.0 + 26.0 * k as f32, 8.0)).sum();
    bow.mix(&fist.mix(count, open), ease(84.0, 16.0) - ease(228.0, 26.0)).mix(down, press)
}

/// 방금 넣은 몸을 그을린 놋쇠로 바꾼다.
fn cast(out: &mut [Instance]) {
    out.iter_mut().for_each(|i| (i.material, i.form) = (PLAIN, CAST));
}

/// 뼈대로 움직이는 몸. 당목의 놋쇠와, 두 사람이 남긴 놋쇠다.
pub fn figures(s: &mut Stage, world: &World, casts: &[Cast; 2], t: f32) {
    let first = s.out.len();
    let tick = world.tick as f32 + t;
    // 빈 통을 내려다본다. 누구에게도 닿지 않고 아무것도 누르지 않는다.
    dangmok::figure(s, &gesture((world.level.floor.as_ref().map_or(0, |f| f.belfry.lodge.beat) as f32 + t) % LOOP), spot(LODGE, BRASS[0], BRASS[1], FLOOR), FRAC_PI_2, Vec3::ONE);
    cast(&mut s.out[first..]);
    shadow(s.out, world, spot(LODGE, BRASS[0], BRASS[1], FLOOR + 0.4), 3.4);
    let Some(floor) = &world.level.floor else { return };
    floor.belfry.lodge.figures.iter().flatten().for_each(|f| {
        echo(s, f, casts, tick);
        shadow(s.out, world, f.feet() + Vec3::Y * 0.4, 1.4);
    });
}

fn echo(s: &mut Stage, f: &Figure, casts: &[Cast; 2], tick: f32) {
    // 막 부은 쇠가 바닥에서부터 차오른다.
    let grown = ((tick - f.born as f32) / 14.0).clamp(0.05, 1.0);
    let face = Quat::from_rotation_y((-f.way.x).atan2(-f.way.z));
    let model = Mat4::from_scale_rotation_translation(Vec3::new(1.0, 1.0 - (1.0 - grown).powi(3), 1.0), face, f.feet()) * Mat4::from_translation(Vec3::Y * sim::RADIUS);
    // 쟁반을 이면 머리 위에 눕히고, 내려 들면 앞에 세운다.
    let up = f.raised * f.raised * (3.0 - 2.0 * f.raised);
    let tray = Mat4::from_rotation_translation(Quat::from_rotation_x(-1.48 * (1.0 - up)), Vec3::new(0.0, 0.80, -0.98).lerp(Vec3::new(0.0, sim::belfry::lodge::PLATE[0] - sim::RADIUS, 0.0), up));
    let hands = [-0.32, 0.32].map(|x| tray.transform_point3(Vec3::new(x, -0.78, 0.0)));
    let walks = !f.there() || f.at != f.at.floor();
    let first = s.bones.len() as u32 + 1;
    s.bones.extend(casts[f.who].bearing(hands, walks.then_some(tick / 34.0)));
    let from = s.out.len();
    s.out.push(Instance { bones: first, ..instance([One, Two][f.who], Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE.extend(1.0), PLAIN) });
    s.out[from].model = model;
    cast(&mut s.out[from..]);
    let mut plate = instance(LodTray, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.25).extend(1.0), PLAIN);
    plate.model = model * tray;
    plate.form = crate::render::SCAN;
    s.out.push(plate);
}

/// `Event::Cue(8 * 방 + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 태엽을 쥔다. 톱니가 셋 걸린다.
    (0.32, &[Note::new(&IRON, 0.0, 0.06, 360.0, 300.0, 0.7), Note::new(&IRON, 0.07, 0.06, 400.0, 340.0, 0.7), Note::new(&IRON, 0.14, 0.07, 440.0, 370.0, 0.8)]),
    // 놋쇠가 부어져 굳는다.
    (0.55, &[Note::new(&HISS, 0.0, 0.40, 1300.0, 420.0, 0.7), Note::new(&IRON, 0.05, 0.45, 172.0, 165.0, 1.0), Note::new(&TAIKO, 0.05, 0.30, 90.0, 58.0, 0.9)]),
    // 디딜 데가 아니어서 태엽이 풀려 버린다.
    (0.28, &[Note::new(&IRON, 0.0, 0.05, 300.0, 240.0, 0.7), Note::new(&WOOD, 0.06, 0.09, 180.0, 120.0, 0.8)]),
    // 발판이 잠긴다.
    (0.50, &[Note::new(&TAIKO, 0.0, 0.22, 105.0, 62.0, 1.0), Note::new(&IRON, 0.02, 0.16, 250.0, 200.0, 0.7)]),
    // 발판이 들린다.
    (0.30, &[Note::new(&WOOD, 0.0, 0.10, 150.0, 210.0, 0.8), Note::new(&IRON, 0.05, 0.10, 240.0, 280.0, 0.4)]),
    // 문이 다 들려 걸린다.
    (0.55, &[Note::new(&IRON, 0.0, 0.30, 210.0, 200.0, 1.0), Note::new(&IRON, 0.10, 0.30, 316.0, 305.0, 0.6), Note::new(&WOOD, 0.0, 0.10, 190.0, 140.0, 0.7)]),
    // 문이 내려앉는다.
    (0.60, &[Note::new(&TAIKO, 0.0, 0.30, 92.0, 48.0, 1.1), Note::new(&IRON, 0.0, 0.26, 180.0, 140.0, 1.0)]),
    super::QUIET,
];

/// `Event::Cue(8 * 방 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    use sim::belfry::lodge as rules;
    match n {
        rules::CAST => {
            fx::sparks(out, at + Vec3::Y * 0.2, age, (18, 3.6), seed);
            if age < 30.0 {
                fx::floor(out, at + Vec3::Y * 0.06, 1.2 + 0.07 * age, (hex(0xffa040), 0.8 * (1.0 - age / 30.0)), (0, 0.0));
            }
        }
        rules::PRESS | rules::RAISED | rules::SHUTS => fx::sparks(out, at + Vec3::Y * 0.1, age, (7, 2.4), seed),
        rules::MISS if age < 24.0 => fx::puff(out, at + Vec3::Y * 0.3, 0.5, hex(0x6a5a50), (seed, age / 24.0)),
        _ => {}
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[LodUpper];

/// 길이 지나지만 `decor`와 `still`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(p: Vec3) -> bool {
    polar(LODGE, p)[0] < SHAFT
}
