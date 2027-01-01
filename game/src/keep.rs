//! 새 4층 "그렝이의 옛 성"의 모습. 자리와 규칙은 `sim::keep`, 모형은 `assets/scans/keep.py`가 정한다.
//!
//! 여기에는 모든 방이 함께 쓰는 것만 둔다: 한 채인 아성의 벽과 갱, 문과 호박빛 작업등, 돌판 길과 그 받침. 방의 모습은 저마다의 파일에 있다. 널과 들보와 난간은 유리홀의 연장(`glass`)을 그대로 쓴다.

pub mod attic;
pub mod cellar;
pub mod court;
pub mod foot;
pub mod model;
pub mod ring;

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Mat3, Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::folk::Stand;
use sim::keep::{AXIS, ATTIC, CELLAR, COURT, DOOR, FOOT, HOLE, MODEL, RING, SHAFT, WALL, amber, lamps, spot, turn};
use sim::level::{Block, Level, Look, Switch, SwitchKind};

use crate::belfry::lamp;
use crate::glass::{along, beam, facing, pool};
use crate::hall;
use crate::models::{hex, instance, random};
use crate::render::{GLOW, Instance, LUCENT};
use crate::roof::{FLAME, RIDGES, put};
use crate::shapes::Shape::{self, *};
use crate::sound::Note;
use crate::works::Works;
use crate::{devices, fx, worn};

const KIT: &[(Shape, &str)] = &[
    (KeeWall0, "KeeWall0"),
    (KeeWall1, "KeeWall1"),
    (KeeWall2, "KeeWall2"),
    (KeeWall3, "KeeWall3"),
    (KeeGate, "KeeGate"),
    (KeeOuter, "KeeOuter"),
    (KeeOuterGate, "KeeOuterGate"),
    (KeePier, "KeePier"),
    (KeeLining, "KeeLining"),
    (KeeRim, "KeeRim"),
    (KeeFloor, "KeeFloor"),
    (KeeFlag0, "KeeFlag0"),
    (KeeFlag1, "KeeFlag1"),
    (KeeFlag2, "KeeFlag2"),
    (KeeCurb0, "KeeCurb0"),
    (KeeCurb1, "KeeCurb1"),
    (KeePanel0, "KeePanel0"),
    (KeePanel1, "KeePanel1"),
    (KeeDoor, "KeeDoor"),
    (KeePortal, "KeePortal"),
    (KeeAmber, "KeeAmber"),
    (KeeAmberGlass, "KeeAmberGlass"),
    (KeeHook, "KeeHook"),
    (KeeGrate, "KeeGrate"),
    (KeeVault, "KeeVault"),
];

/// `shapes::PACKS`에 드는 옛 성의 묶음. 맨 앞이 그림을 가진 함께 쓰는 GLB이고, 나머지는 그 그림을 재질의 이름으로 빌린다. 차례는 `Shape`의 칸과 같다.
pub const FILES: &[(&[u8], &[(Shape, &str)])] = &[
    (include_bytes!("../assets/scans/keep.glb"), KIT),
    (include_bytes!("../assets/scans/kee_court.glb"), court::PARTS),
    (include_bytes!("../assets/scans/kee_attic.glb"), attic::PARTS),
    (include_bytes!("../assets/scans/kee_ring.glb"), ring::PARTS),
    (include_bytes!("../assets/scans/kee_model.glb"), model::PARTS),
    (include_bytes!("../assets/scans/kee_cellar.glb"), cellar::PARTS),
    (include_bytes!("../assets/scans/kee_foot.glb"), foot::PARTS),
];

/// 모형은 `FILES`에 있어 `kits`는 비었다. 알림의 번호: 방 n이 8n부터 여덟 개, 48부터는 그렝이와의 싸움이다.
pub const WORKS: Works = Works { kits: &[], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: SOUNDS.as_flattened() };

/// 가장 큰 값과 음표.
type Sound = (f32, &'static [Note]);
const QUIET: Sound = (0.0, &[]);
static SOUNDS: [[Sound; 8]; 7] = [court::SOUNDS, attic::SOUNDS, ring::SOUNDS, model::SOUNDS, cellar::SOUNDS, foot::SOUNDS, foot::DUEL];

fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let rooms = [court::cue, attic::cue, ring::cue, model::cue, cellar::cue, foot::cue, foot::struck];
    if let Some(own) = rooms.get(usize::from(n / 8)) {
        own(out, at, n % 8, age, seed);
    }
}

/// 옛 성 안의 방인지. 마당만 하늘이 트여 비가 든다.
pub fn dry(world: &World) -> bool {
    world.place() == Place::Keep && world.room() != Some(COURT) && !world.peering()
}

/// 지금 방의 빛을 고친다.
pub fn mood(world: &World, t: f32, mood: &mut hall::Mood, glows: &mut Vec<hall::Lamp>) {
    let Some(room) = world.room().filter(|_| world.place() == Place::Keep) else { return };
    // 갱의 맨 밑까지 보여야 하므로 빗발 속의 안개를 옅게 한다.
    mood.density *= if room == COURT { 0.42 } else { 0.55 };
    // 들창의 틈으로는 비 오는 마을이 보인다.
    if room != COURT && !world.peering() {
        mood.wet = 0.0;
        mood.key *= 0.35;
    }
    if matches!(room, MODEL | CELLAR | FOOT) && !world.peering() {
        // 하늘이 없는 방이다. 벌어진 줄눈 뒤는 어둠뿐이고 구름바다도 없다.
        (mood.weather, mood.shut) = (None, 1.0);
        mood.mist *= if room == FOOT { 0.55 } else { 0.16 };
        if room == CELLAR {
            // 등이 드문 굴이라 고루 도는 빛을 조금 더 준다. 어둠 속에서도 사람의 얼굴이 보인다.
            mood.low *= 1.7;
            mood.high *= 1.7;
        }
    }
    if room == COURT {
        // 맨 밑의 등이 갱의 속벽과 물을 비춘다. 이 층이 가는 데라 멀리서도 읽혀야 한다.
        glows.push(hall::Lamp { at: AXIS[room] + BOTTOM + Vec3::Y * 4.0, radius: 34.0, color: hex(EMBER) * 95.0, seed: 3.0 });
    }
    if room == FOOT && let Some(b) = world.level.floor.as_ref().and_then(|f| f.boss.as_ref()) {
        // 그렝이가 짐 끝에 걸고 다니는 등. 어두운 물 위에서 그의 몸과 발치가 어디서나 읽힌다.
        glows.push(hall::Lamp { at: b.prev_pos.lerp(b.pos, t) + b.facing * 1.9 + b.facing.cross(Vec3::Y) * -1.2 + Vec3::Y * 2.2, radius: 9.0, color: hex(EMBER).lerp(Vec3::ONE, 0.35) * 9.0, seed: 7.0 });
    }
    [court::mood, attic::mood, ring::mood, model::mood, cellar::mood, foot::mood][room](world, t, mood, glows);
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    court::decor(out);
    attic::decor(out);
    ring::decor(out);
    model::decor(out, level);
    cellar::decor(out);
    foot::decor(out);
    work_lamp(out, exit_lamp(), exit_side());
    for room in COURT..=FOOT {
        lamps(room).iter().for_each(|&at| lamp(out, at));
        if let Some((sill, inward)) = amber(room) {
            work_lamp(out, sill + inward.cross(Vec3::Y) * beside_door(room) + Vec3::Y * 3.5 - inward * reach(room), inward);
        }
    }
}

/// 작업등이 걸린 자리가 문의 가운데에서 떨어진 거리와, 문이 선 자리에서 벽의 낯까지 물러난 거리.
fn beside_door(room: usize) -> f32 {
    if matches!(room, COURT | ATTIC) { 3.3 } else { 3.1 }
}

fn reach(room: usize) -> f32 {
    // 아성의 문은 벽 속에 섰고, 다른 문은 벽 한 폭 앞에 섰다.
    match room { COURT => -0.05, ATTIC => -0.9, _ => 0.52 }
}

fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    let Some(room) = world.room() else { return };
    for (n, &at) in lamps(room).iter().enumerate() {
        worn::fire(out, at + FLAME - Vec3::Y * 0.05, 0.22, 1.0, time, n as u32 * 7);
    }
    doors(out, world, room);
    [court::scene, attic::scene, ring::scene, model::scene, cellar::scene, foot::scene][room](out, world, time, t);
    if room == RING {
        // 고리의 어디서나 갱 건너로 보이는, 나갈 문의 작업등.
        fx::sprite(out, exit_lamp() + facing(exit_side()) * AMBER, 6.0, (hex(EMBER) * 1.2, 0.8), (0, 0.0, 0.0));
    }
    if matches!(room, COURT | RING | ATTIC) {
        // 갱의 맨 밑에서 이 층의 처음부터 끝까지 켜져 있는 빛. 멀리서도 한 점으로 읽힌다.
        let at = AXIS[room] + BOTTOM;
        for (size, strength) in [(17.0, 0.34), (6.5, 0.75), (2.6, 1.0)] {
            fx::sprite(out, at, size, (hex(EMBER) * 1.3, strength), (0, 0.0, 0.0));
        }
    }
}

/// 호박빛 작업등의 빛깔. 가는 데를 가리킬 때만 쓴다.
pub const EMBER: u32 = 0xff9a3c;
/// `KeeAmber`의 원점에서 불꽃까지.
pub const AMBER: Vec3 = Vec3::new(0.0, -0.58, 0.95);
/// 갱의 맨 밑에 켜진 작업등의 불꽃. 아성의 가운데에서 잰다.
pub const BOTTOM: Vec3 = Vec3::new(0.0, 3.4, 0.0);

/// 고리 방의 안쪽에서, 비 치는 다리로 나가는 문 곁에 걸린 작업등과 그 팔이 뻗은 쪽.
fn exit_lamp() -> Vec3 {
    spot(RING, WALL[0] + 0.1, GATES[3][0] + 6.4, GATES[3][1] + 4.6)
}

fn exit_side() -> Vec3 {
    -(turn(GATES[3][0] + 6.4) * Vec3::X)
}

/// 벽에 걸린 큰 작업등. `at`은 벽에 박힌 자리이고 `ahead`로 팔이 나온다.
pub fn work_lamp(out: &mut Vec<Instance>, at: Vec3, ahead: Vec3) {
    let rot = facing(ahead);
    put(out, KeeAmber, at, rot, Vec3::ONE);
    out.push(instance(KeeAmberGlass, at, rot, Vec3::ONE, (hex(EMBER) * 2.6).extend(1.0), GLOW));
    fx::sprite(out, at + rot * AMBER, 3.4, (hex(EMBER), 0.55), (0, 0.0, 0.0));
}

/// 방의 문들. 들어선 사람의 등 뒤에 선 눈이 문을 넘어가 있으면 그 문은 그리지 않는다. 문의 등짝이 화면을 덮는다.
fn doors(out: &mut Vec<Instance>, world: &World, room: usize) {
    let floor = world.level.floor.as_ref().expect("층 안이다");
    let entrance = [sim::keep::court::door()];
    for (at, inward) in floor.passages.iter().flat_map(|d| d.ends).chain(entrance).filter(|e| floor.room(e.0) == room) {
        let behind = |i: usize| {
            let off = world.cameras[i].pose().eye - at;
            world.players[i].is_some() && off.dot(inward) < 0.4 && off.length() < 16.0
        };
        if (0..2).any(behind) {
            continue;
        }
        // 둥근 벽의 문은 벽의 구멍에 끼우고, 벽이 없는 데에는 벽 한 폭을 함께 세운다.
        let [r, a] = sim::keep::polar(room, at);
        let (foot, ahead, portal) = match room {
            COURT | RING if r < WALL[1] => (spot(room, WALL[0], a, at.y), -(turn(a) * Vec3::X), false),
            ATTIC => (spot(room, WALL[1], a, at.y), turn(a) * Vec3::X, false),
            _ => (at - inward * 0.5, inward, true),
        };
        put(out, KeeDoor, foot, facing(ahead), Vec3::ONE);
        if portal {
            put(out, KeePortal, foot, facing(ahead), Vec3::ONE);
        }
    }
}

/// 스위치의 그림. 석공의 궤에서 얻는 기술은 여기서 그리고, 나머지는 방의 `gear`가 그린다. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다.
pub fn gear(out: &mut Vec<Instance>, world: &World, s: &Switch, age: Option<f32>, time: f32) {
    if let SwitchKind::Orb(_) = s.kind {
        crate::roof::gear(out, s.pos, age.is_some(), time);
    }
    if let Some(room) = world.room() {
        [court::gear, attic::gear, ring::gear, model::gear, cellar::gear, foot::gear][room](out, world, s, age, time);
    }
}

/// 혼자일 때 등에서 비친 짝. `out[first..]`에 그려 둔 짝의 몸을 그을음 같은 그늘로 바꾸고, 허리의 등만 켜 둔다. 갱 건너에서도 그 불로 읽힌다.
pub fn shaded(out: &mut Vec<Instance>, first: usize, stand: &Stand, tick: u32) {
    let breath = 0.72 + 0.05 * ((tick + stand.feet.x as u32) as f32 * 0.04).sin();
    for part in &mut out[first..] {
        part.color = (Vec3::new(0.05, 0.035, 0.03)).extend(part.color.w * breath);
        part.form = LUCENT;
    }
    let wick = stand.feet + Vec3::Y * 0.9 + stand.facing.cross(Vec3::Y) * 0.25;
    for (size, strength) in [(4.2, 0.35), (1.1, 0.9)] {
        fx::sprite(out, wick, size, (hex(0xffd9a0), strength), (0, 0.0, 0.0));
    }
}

// --- 돌판과 받침 -------------------------------------------------------------------

/// 굽은 길에 깐 헌 돌판. 길의 폭에 맞춰 나란히 놓고, 줄마다 어긋난다. 윗면이 길의 점들을 지난다.
pub fn paved(out: &mut Vec<Instance>, road: &[Vec3], half: f32) {
    let across = (2.0 * half / 1.5).round().max(1.0);
    for (n, (at, dir)) in along(road, 0.97).into_iter().enumerate() {
        let side = Vec3::Y.cross(dir).normalize_or(Vec3::X);
        let rot = Quat::from_mat3(&Mat3::from_cols(side, dir.cross(side), dir));
        let count = across as usize + n % 2;
        let wide = 2.0 * half / count as f32;
        for k in 0..count {
            let luck = |i: u32| random((n * 31 + k * 7) as u32 + i + (at.x * 3.0).abs() as u32);
            let off = side * (wide * (k as f32 + 0.5) - half + 0.05 * (luck(0) - 0.5));
            let shape = [KeeFlag0, KeeFlag1, KeeFlag2][(luck(1) * 3.0) as usize % 3];
            let flip = Quat::from_rotation_y(if luck(2) < 0.5 { PI } else { 0.0 });
            put(out, shape, at + off - Vec3::Y * 0.035 * luck(3), rot * flip, Vec3::new(wide / 1.5, 1.0, 1.03));
        }
    }
}

/// 둘레를 따라 굽은 바닥 `sim::keep::deck`에 깐 돌판.
pub fn arc_paved(out: &mut Vec<Instance>, room: usize, [inner, outer]: [f32; 2], [from, to]: [f32; 2], y: f32) {
    let rows = ((outer - inner) / 1.5).round().max(1.0);
    let deep = (outer - inner) / rows;
    for row in 0..rows as usize {
        let r = inner + deep * (row as f32 + 0.5);
        let road: Vec<Vec3> = (0..=((to - from) / 3.0).ceil() as usize).map(|k| spot(room, r, (from + 3.0 * k as f32).min(to), y)).collect();
        paved(out, &road, deep / 2.0);
    }
}

/// 상자 하나를 헌 판으로 싼다. 아직 제 모형이 없는 덩어리의 대역이다. 넓은 낯마다 널을 깔고, 돌이면 돌벽을 세운다.
// shortcut: 방의 갈래가 제 모형을 그리면 부르지 않는다
pub fn clad(out: &mut Vec<Instance>, b: &Block, stone: bool) {
    if stone && b.half.y > 0.6 {
        // 네 옆의 돌벽 한 폭씩.
        for k in 0..4 {
            let rot = b.rot * Quat::from_rotation_y(k as f32 * FRAC_PI_2);
            let (half, deep) = if k % 2 == 0 { (b.half.x, b.half.z) } else { (b.half.z, b.half.x) };
            if half < 0.7 {
                continue;
            }
            let count = (half / 2.0).ceil();
            let rows = (b.half.y / 2.4).ceil();
            for n in 0..(count * rows) as usize {
                let (x, y) = (half * ((2 * (n % count as usize) + 1) as f32 / count - 1.0), 2.0 * b.half.y / rows);
                let shape = if (n + k) % 3 == 1 { KeePanel1 } else { KeePanel0 };
                put(out, shape, b.center + rot * Vec3::new(x, y * (n / count as usize) as f32 - b.half.y, deep - 0.05), rot, Vec3::new(half / count / 2.0, y / 4.4, 1.0));
            }
        }
        return;
    }
    for (up, one, two) in [(Vec3::Y, Vec3::X, Vec3::Z), (Vec3::X, Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X, Vec3::Y)] {
        let (thick, a, c) = (b.half.dot(up), b.half.dot(one), b.half.dot(two));
        if a.min(c) < 0.6 {
            continue;
        }
        // 널은 긴 쪽으로 눕고, 큰 낯에는 넓은 널을 쓴다.
        let ((long, x), (wide, z)) = if a > c { ((a, one), (c, two)) } else { ((c, two), (a, one)) };
        let count = (2.0 * wide / 1.0).round().max(1.0);
        let pieces = (2.0 * long / 7.0).ceil();
        for sign in [-1.0, 1.0] {
            let up = up * sign;
            let rot = b.rot * Quat::from_mat3(&Mat3::from_cols(x, up, x.cross(up)));
            for n in 0..count as usize * pieces as usize {
                let (row, col) = (n / pieces as usize, n % pieces as usize);
                let at = up * thick + z * (wide * ((2 * row + 1) as f32 / count - 1.0)) + x * (long * ((2 * col + 1) as f32 / pieces - 1.0));
                put(out, if (row + col) % 2 == 0 { GlaPlank0 } else { GlaPlank1 }, b.center + b.rot * at, rot, Vec3::new(2.0 * long / pieces, 1.0, 2.0 * wide / count / 0.46));
            }
        }
    }
}

/// 벽에서 길 밑으로 내민 부러진 옛 도리와 그 버팀목. 갱 위로 나간 길을 이것이 받친다.
pub fn brackets(out: &mut Vec<Instance>, room: usize, road: &[Vec3], half: f32, step: f32) {
    for (n, (at, _)) in along(road, step).into_iter().enumerate() {
        let [r, a] = sim::keep::polar(room, at);
        let (inner, y) = (r - half - 0.5 - 0.7 * random(n as u32 * 3 + 11), at.y - 0.75);
        if inner < WALL[0] - 3.0 {
            beam(out, spot(room, WALL[0] + 0.6, a, y), spot(room, inner, a, y), 1.8);
            let mid = (inner + 1.6).min(r);
            beam(out, spot(room, WALL[0] + 0.3, a, y - 0.75 * (WALL[0] - mid) - 0.6), spot(room, mid, a, y - 0.25), 1.35);
        }
    }
    // 도리를 따라 길의 두 모서리를 잇는 들보
    for by in [half - 0.5, 0.5 - half] {
        for pair in sim::keep::beside(road, by).chunks(5).collect::<Vec<_>>().windows(2) {
            beam(out, pair[0][0] - Vec3::Y * 0.42, pair[1][0] - Vec3::Y * 0.42, 1.1);
        }
    }
}

// --- 한 채인 아성 ------------------------------------------------------------------

/// 아성에 난 문들: 각과 문지방의 높이.
const GATES: [[f32; 2]; 4] = [[330.0, 66.0], [145.0, 64.0], [215.0, 42.0], [35.0, 30.0]];
/// 벽 한 단의 높이와 벽 한 칸의 각. `keep.py`의 `TALL`과 `BAY`다.
const TALL: f32 = 14.0;
const BAY: f32 = 20.0;
/// 바닥이 꺼져 가장자리만 남은 옛 마루의 높이. 위의 것이 고리 방의 천장이다.
const FLOORS: [f32; 2] = [51.0, 23.0];

/// 아성의 바깥벽 가운데 천장 위에서 보이는 쪽. 두 문이 뚫렸다.
fn outer(out: &mut Vec<Instance>, room: usize) {
    let (low, high) = (36.0, 78.0);
    let [upper, lower] = [GATES[1], GATES[2]];
    let step = (lower[0] - upper[0] - BAY) / 3.0;
    let between = (0..3).map(|k| upper[0] + BAY / 2.0 + step * (k as f32 + 0.5));
    let ends = (0..3).flat_map(|k| { let far = BAY * (k as f32 + 1.0); [upper[0] - far, lower[0] + far] });
    let mut column = |a: f32, mut y: f32, to: f32| while y < to - 1.0 {
        put(out, KeeOuter, AXIS[room] + Vec3::Y * y, turn(a), Vec3::ONE);
        y += TALL;
    };
    between.chain(ends).for_each(|a| column(a, low, high));
    for [a, y] in [upper, lower] {
        column(a, y - 2.0 - TALL * ((y - 2.0 - low) / TALL).ceil(), y - 2.0);
        column(a, y + TALL, high);
    }
    for [a, y] in [upper, lower] {
        put(out, KeeOuterGate, AXIS[room] + Vec3::Y * y, turn(a), Vec3::ONE);
    }
}

/// 아성의 벽을 `low`부터 `high`까지 세운다. 어느 방에서 보아도 같은 벽이다.
fn shell(out: &mut Vec<Instance>, room: usize, [low, high]: [f32; 2]) {
    let base = AXIS[room];
    let mut gates: Vec<[f32; 2]> = GATES.into_iter().filter(|g| (low - 2.0..high - 3.0).contains(&g[1])).collect();
    gates.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut column = |a: f32, from: f32, to: f32, n: usize| {
        let mut y = from;
        let mut tier = n;
        while y < to - 1.0 {
            put(out, [KeeWall0, KeeWall1, KeeWall3, KeeWall2][(tier * 3 + tier / 4) % 4], base + Vec3::Y * y, turn(a), Vec3::ONE);
            (y, tier) = (y + TALL, tier + 1);
        }
    };
    let own: &[f32] = match room { COURT => &[66.0, 64.0], RING => &[42.0, 30.0], _ => &[] };
    let mut seams = vec![];
    for (n, [a, y]) in gates.iter().copied().enumerate() {
        let next = gates[(n + 1) % gates.len()][0] + if n + 1 == gates.len() { 360.0 } else { 0.0 };
        let gap = next - a - BAY;
        let count = (gap / BAY).ceil().max(1.0);
        for k in 0..count as usize {
            column(a + BAY / 2.0 + gap * (k as f32 + 0.5) / count, low, high, k + n * 5);
            seams.push(a + BAY / 2.0 + gap * k as f32 / count);
        }
        seams.push(next - BAY / 2.0);
        column(a, y + TALL, high, n + 1);
        let below = ((y - 2.0 - low) / TALL).ceil().max(0.0);
        column(a, y - 2.0 - TALL * below, y - 2.0, n);
    }
    for [a, y] in gates {
        put(out, KeeGate, base + Vec3::Y * y, turn(a), Vec3::ONE);
        // 제 방의 문은 `doors`가 그린다. 다른 방의 문은 갱 건너에서 보일 뿐이다.
        if !own.contains(&y) {
            put(out, KeeDoor, base + sim::keep::around(WALL[0], a, y), facing(-(turn(a) * Vec3::X)), Vec3::ONE);
        }
    }
    for a in seams {
        for n in 0..((high - low) / TALL).round() as usize {
            put(out, KeePier, base + Vec3::Y * (low + TALL * n as f32), turn(a), Vec3::ONE);
        }
    }
}

/// 무너져 가장자리만 남은 옛 마루 한 바퀴. `size`는 반지름의 배율이다.
fn ledge(out: &mut Vec<Instance>, at: Vec3, size: f32) {
    (0..8).for_each(|k| put(out, KeeFloor, at, turn(45.0 * k as f32 + 90.0 * size), Vec3::new(size, 1.0, size)));
}

/// 갱 한가운데로 늘어진 거중기의 밧줄과, 마당 위의 벽에서 벽으로 건너지른 거중기의 들보, 맨 밑의 작업등. 방 0, 2, 5에서 같은 자리다.
fn hoist(out: &mut Vec<Instance>, room: usize) {
    const TOP: f32 = 84.0;
    let at = AXIS[room];
    if room != FOOT {
        for side in [-1.6, 1.6] {
            let across = turn(62.0);
            let to = |x: f32, y: f32| at + across * Vec3::new(x, y, side);
            for [from, end] in [[-35.0, -11.5], [-12.5, 12.5], [11.5, 35.0]] {
                beam(out, to(from, TOP), to(end, TOP), 3.0);
            }
            for s in [-1.0, 1.0] {
                beam(out, to(s * 34.4, TOP - 14.0), to(s * 19.0, TOP - 0.5), 2.2);
                beam(out, to(s * 34.4, TOP - 7.0), to(s * 27.0, TOP - 0.5), 1.6);
            }
        }
        for x in [-9.0, 0.0, 9.0] {
            beam(out, at + turn(62.0) * Vec3::new(x, TOP - 0.5, -2.4), at + turn(62.0) * Vec3::new(x, TOP - 0.5, 2.4), 1.8);
        }
    }
    devices::cord(out, CordRope, at + Vec3::Y * 6.2, at + Vec3::Y * if room == FOOT { 52.0 } else { TOP }, 3.2);
    // 주춧돌 곁의 외기둥에 걸린 작업등
    let post = at + Vec3::new(-0.95, 0.0, 0.0);
    beam(out, post, post + Vec3::Y * 4.8, 1.1);
    beam(out, post + Vec3::new(-1.6, 0.0, 0.0), post + Vec3::Y * 2.4, 0.8);
    put(out, KeeAmber, at + BOTTOM - Vec3::new(0.95, AMBER.y, 0.0), facing(Vec3::X), Vec3::ONE);
    out.push(instance(KeeAmberGlass, at + BOTTOM - Vec3::new(0.95, AMBER.y, 0.0), facing(Vec3::X), Vec3::ONE, (hex(EMBER) * 2.6).extend(1.0), GLOW));
}

/// 갱의 속벽과 테. 마당의 밑에서 밑둥의 천장까지다.
fn shaft(out: &mut Vec<Instance>, room: usize) {
    let at = AXIS[room];
    for k in 0..8 {
        put(out, KeeLining, at + Vec3::Y * (FLOORS[1] - 10.0), turn(45.0 * k as f32), Vec3::ONE);
        put(out, KeeRim, at + Vec3::Y * (FLOORS[1] - 0.2), turn(45.0 * k as f32 + 9.0), Vec3::ONE);
    }
    // 고리 방의 바닥. 갱의 테까지 남아 있다.
    for (size, down) in [(1.0, 0.0), (0.78, 0.06), (0.62, 0.12), (0.56, 0.34)] {
        ledge(out, at + Vec3::Y * (FLOORS[1] - down), size);
    }
}

/// 방의 구역보다 넓게 보이는 것: 한 채인 아성과 갱, 거중기의 밧줄, 맨 밑의 등. 방 0, 2, 5에서 같은 자리에 있다.
pub fn surround(out: &mut Vec<Instance>, room: usize) {
    let at = AXIS[room];
    match room {
        COURT => {
            shell(out, room, [50.0, 92.0]);
            shell(out, room, [22.0, 50.0]);
            ledge(out, at + Vec3::Y * FLOORS[0], 1.0);
        }
        RING => {
            shell(out, room, [22.0, 50.0]);
            shell(out, room, [50.0, 78.0]);
            ledge(out, at + Vec3::Y * FLOORS[0], 1.0);
        }
        FOOT => ledge(out, at + Vec3::Y * FLOORS[0], 1.0),
        ATTIC => outer(out, room),
        _ => {}
    }
    if matches!(room, COURT | RING | FOOT) {
        shaft(out, room);
        hoist(out, room);
        // 물판의 옆낯은 흰 거품이라, 밑둥에서는 저수조의 벽 속까지 넓혀 가린다.
        pool(out, at - Vec3::Y * 4.0, if room == FOOT { 80.0 } else { 36.0 });
    }
    [court::beyond, attic::beyond, ring::beyond, model::beyond, cellar::beyond, foot::beyond][room](out);
    if matches!(room, COURT | ATTIC | RING) {
        for ridge in RIDGES {
            put(out, ridge, at + Vec3::Y * 2.0, Quat::from_rotation_y(0.7 + room as f32), Vec3::new(170.0, 66.0, 170.0));
        }
    }
}

/// 곧은 벽 한 줄. `from`에서 `to`까지이고 낯은 `ahead`를 본다.
pub fn panels(out: &mut Vec<Instance>, from: Vec3, to: Vec3, ahead: Vec3, high: f32) {
    let long = from.distance(to);
    let count = (long / 4.0).round().max(1.0);
    for n in 0..count as usize {
        put(out, if n % 3 == 1 { KeePanel1 } else { KeePanel0 }, from.lerp(to, (n as f32 + 0.5) / count), facing(ahead), Vec3::new(long / count / 4.0, high / 4.4, 1.0));
    }
}

/// 바위를 판 굴: 두 옆의 돌벽과, 세 걸음마다 선 나무 틀과 천장 널. `half`는 벽까지의 거리다.
pub fn bored(out: &mut Vec<Instance>, road: &[Vec3], half: f32, high: f32) {
    for (n, (at, dir)) in along(road, 1.9).into_iter().enumerate() {
        let side = dir.with_y(0.0).normalize().cross(Vec3::Y);
        for s in [-1.0, 1.0] {
            put(out, if (n + usize::from(s > 0.0)) % 5 == 2 { KeePanel1 } else { KeePanel0 }, at + side * s * half, facing(-side * s), Vec3::new(0.52, high / 4.4, 1.0));
        }
        let up = Vec3::Y * (high - 0.25);
        if n % 2 == 0 {
            for s in [-1.0, 1.0] {
                beam(out, at + side * s * (half - 0.12), at + side * s * (half - 0.12) + up, 0.9);
            }
            beam(out, at - side * (half + 0.2) + up, at + side * (half + 0.2) + up, 1.0);
        }
        for k in 0..2 {
            put(out, GlaPlank0, at + dir * (k as f32 - 0.5) * 0.95 + Vec3::Y * (high + 0.02), facing(dir) * Quat::from_rotation_z(PI), Vec3::new(2.0 * half + 0.5, 1.0, 2.15));
        }
    }
}

/// 규칙의 문 높이. `keep.py`의 문틀이 이것에 맞춰져 있다.
const _: () = assert!(DOOR == 4.4 && SHAFT == 13.0 && HOLE == 18.0 && MODEL + 1 == CELLAR);

/// 이 방의 규칙이 놓은 돌과 널(`Look::Stage`).
pub fn blocks(level: &Level, room: usize) -> impl Iterator<Item = &Block> {
    let [west, east] = sim::keep::SPANS[room];
    level.blocks.iter().filter(move |b| b.look == Look::Stage && (west - 21.0..east + 21.0).contains(&b.center.x) && b.center.y > -20.0)
}

#[cfg(test)]
mod tests;
