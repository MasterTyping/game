//! 시작 화면의 성과 같은 고딕 건축. 화면에 보이는 높은 벽을 버팀벽이나 다발기둥으로 칸칸이 나누고, 칸마다 창을 하나씩 낸다.
//! 층의 다른 소품보다 먼저 놓아, 나머지가 이것을 비켜 간다. 부딪힘이 없으므로 딛고 설 턱으로 보이는 것은 벽에 붙이고 윗면을 기울인다.

use glam::{Quat, Vec3};
use sim::castle::{Floor, Place};
use sim::level::{Block, Level, Look};
use std::f32::consts::{FRAC_PI_2, PI};

use super::{Bounds, Near, Spot, Spots, bulk, column, seen};
use crate::models::{Rig, hex, instance};
use crate::render::{BRICK, GLOW, Instance, PLAIN, RUNE, SPRITE};
use crate::shapes::Shape::{self, *};
use crate::{forms, fx};

/// 층마다 다른 빛깔과 부재.
struct Style {
    /// 돌에 곱하는 빛깔. 그을음, 습기, 보랏빛 하늘이 물든 정도다.
    stone: u32,
    /// 유리에 비친 빛. 과일과 위험 표시보다 어두워야 한다.
    panes: [u32; 2],
    lamp: u32,
    /// 벽을 나누는 것이 버팀벽이 아니라 다발기둥인지.
    clustered: bool,
    /// 기둥 사이의 거리.
    step: f32,
    /// 칸마다 차례로 내는 창과, 다섯 칸에 하나씩 놓는 볼거리.
    bays: &'static [Shape],
    feature: &'static [Shape],
    cloths: [u32; 2],
}

fn style(place: Place) -> &'static Style {
    match place {
        // 안뜰의 큰 창은 층을 깨야 켜지므로, 늘 켜진 창은 그보다 어둡다.
        Place::Hub => &Style { stone: 0xffffff, panes: [0xb8682a, 0xa05a24], lamp: 0xffb052, clustered: false, step: 7.0, bays: &[Lancet, Loops], feature: &[Oriel, Niche, Rose], cloths: [0x4a5f9c, 0x8c3a34] },
        Place::Garden | Place::Rooms | Place::Shop => &Style { stone: 0xffffff, panes: [0xe88a34, 0xd87a2c], lamp: 0xffb052, clustered: false, step: 7.0, bays: &[Lancet, Loops], feature: &[Oriel, Niche, Rose], cloths: [0x4a5f9c, 0x8c3a34] },
        Place::Clock => &Style { stone: 0xd2c4bc, panes: [0xd8762a, 0xa8501e], lamp: 0xff9a3c, clustered: true, step: 7.0, bays: &[Loops, Lancet, Loops], feature: &[Rose, Niche], cloths: [0x7c3428, 0x2f6a68] },
        Place::Crystal => &Style { stone: 0xe4ecf4, panes: [0x3c9aa0, 0x4c84a8], lamp: 0x9ce8e0, clustered: true, step: 7.0, bays: &[Lancet], feature: &[Rose, Niche], cloths: [0x2f7a80, 0x6a4a8c] },
        Place::Heart => &Style { stone: 0xc8bce0, panes: [0x7a4cc0, 0x9c4c9c], lamp: 0xc79cff, clustered: false, step: 7.0, bays: &[Lancet, Niche, Loops], feature: &[Rose, Oriel], cloths: [0x4c3c94, 0x7c2c5c] },
        Place::Throne => &Style { stone: 0xf6eaf4, panes: [0xd8964c, 0xb8688c], lamp: 0xffd08c, clustered: true, step: 14.0, bays: &[Lancet], feature: &[Rose], cloths: [0x7a3a8c, 0xa8404c] },
    }
}

/// 모형이 차지하는 자리: 원점에서 잰 낮은 모서리와 높은 모서리. `Lancet`보다 앞의 도형은 없다.
pub(super) fn reach(shape: u32) -> Option<[Vec3; 2]> {
    const KIT: [(Shape, [[f32; 3]; 2]); 25] = [
        (Lancet, [[-1.63, -0.2, -0.05], [1.63, 6.25, 0.36]]),
        (LancetGlass, [[-0.96, 0.25, 0.0], [0.96, 5.3, 0.1]]),
        (Loops, [[-1.23, -0.05, -0.02], [1.23, 3.3, 0.3]]),
        (LoopsGlass, [[-0.72, 0.2, 0.0], [0.72, 1.97, 0.1]]),
        (Rose, [[-2.34, -2.34, 0.0], [2.34, 2.34, 0.33]]),
        (RoseGlass, [[-1.64, -1.64, 0.0], [1.64, 1.64, 0.1]]),
        (Buttress, [[-0.57, 0.0, 0.0], [0.57, 3.0, 0.48]]),
        (ButtressHead, [[-0.63, 0.0, 0.0], [0.63, 3.25, 0.55]]),
        (Pier, [[-0.67, 0.0, 0.0], [0.67, 3.01, 0.54]]),
        (Capital, [[-0.82, 0.0, 0.0], [0.82, 0.9, 0.76]]),
        (Plinth, [[-0.73, 0.0, 0.0], [0.73, 0.92, 0.63]]),
        (Corbel, [[-1.01, 0.0, 0.0], [1.01, 1.05, 0.42]]),
        (Crenel, [[-1.01, -0.01, -0.45], [1.01, 1.44, 0.45]]),
        (Niche, [[-1.06, 0.0, -0.05], [1.06, 4.65, 0.52]]),
        (Sconce, [[-0.23, -0.36, 0.0], [0.23, 0.7, 0.68]]),
        (Gargoyle, [[-0.9, -0.44, -0.03], [0.9, 1.02, 1.25]]),
        (Oriel, [[-1.28, -0.01, -0.06], [1.28, 6.42, 1.0]]),
        (OrielGlass, [[-0.85, 1.55, 0.05], [0.85, 2.95, 0.7]]),
        (Pennon, [[-1.04, -2.8, -0.02], [1.04, 0.16, 0.32]]),
        (Gate, [[-2.34, -0.01, 0.0], [2.34, 5.18, 0.45]]),
        (Chandelier, [[-0.92, -2.22, -0.92], [0.92, 0.02, 0.92]]),
        (Flames, [[-0.87, -1.42, -0.87], [0.87, -1.05, 0.87]]),
        (Ruin, [[-1.05, -0.12, -0.95], [2.35, 5.4, 1.0]]),
        (Spire, [[-1.02, -0.05, -1.02], [1.02, 3.02, 1.02]]),
        (Arcade, [[-4.12, -0.02, -0.22], [4.12, 4.9, 0.27]]),
    ];
    Some(KIT.get(shape.checked_sub(Lancet as u32)? as usize)?.1.map(Vec3::from_array))
}

fn put(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3, color: Vec3, material: u32) {
    out.push(instance(shape, at, turn, size, color.extend(1.0), material));
}

/// 유리의 폭이 `wide`, 곧은 부분의 높이가 `tall`인 뾰족창. `at`은 곧은 부분의 가운데다. `glow`가 없으면 불이 꺼져 있다.
pub fn window(out: &mut Vec<Instance>, at: Vec3, turn: Quat, [wide, tall]: [f32; 2], stone: u32, glow: Option<Vec3>) {
    let (shapes, foot, size) = sized(at, turn, [wide, tall]);
    put(out, shapes[0], foot, turn, size, hex(stone), PLAIN);
    match glow {
        Some(color) => glass(out, at, turn, [wide, tall], color, GLOW),
        None => glass(out, at, turn, [wide, tall], hex(0x3d4664), PLAIN),
    }
}

/// 낮고 넓은 창은 두 쪽짜리, 나머지는 높은 창이다. 도형 둘과, 원점과 크기.
fn sized(at: Vec3, turn: Quat, [wide, tall]: [f32; 2]) -> ([Shape; 2], Vec3, Vec3) {
    let (shapes, foot, size) = if tall < wide * 1.2 {
        // 아치가 유리보다 한참 높아, 유리가 아니라 창 전체를 맞춘다.
        ([Loops, LoopsGlass], 0.3, [(wide + 0.6) / 2.42, (tall + wide / 2.0 + 0.6) / 3.28])
    } else {
        let high = (tall + wide / 2.0) / 5.0;
        ([Lancet, LancetGlass], 0.28 * high, [wide / 1.9, high])
    };
    (shapes, at - turn * Vec3::Y * (tall / 2.0 + foot), Vec3::new(size[0], size[1], 1.0))
}

/// 창의 유리만. 켜지고 꺼지는 창에 덧그린다.
pub fn glass(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: [f32; 2], color: Vec3, material: u32) {
    let (shapes, at, size) = sized(at, turn, size);
    put(out, shapes[1], at + turn * Vec3::Z * 0.01, turn, size, color, material);
}

/// 쇠막대에 건 문장 깃발. `at`은 막대의 가운데, `tall`은 천의 길이다.
pub fn banner(out: &mut Vec<Instance>, at: Vec3, turn: Quat, tall: f32, cloth: Vec3) {
    // 천은 잿빛이라 밝혀서 물들인다. 짧은 천은 폭도 줄인다.
    put(out, Pennon, at, turn, Vec3::new((tall / 1.9).min(1.15), tall / 2.75, 1.0), cloth * 2.0 + 0.04, PLAIN);
}

/// `foot`에서 `top`까지 벽을 따라 서는 버팀벽이나 다발기둥.
pub fn pillar(out: &mut Vec<Instance>, foot: Vec3, turn: Quat, top: f32, clustered: bool, stone: u32) {
    shaft(out, foot, turn, top, [clustered, clustered, true], stone);
}

/// 다발기둥인지, 기둥머리를 얹는지, 바닥에 서는지. 위가 트인 곳에서는 기둥머리가 디딜 곳처럼 보여 박공을 쓴다.
fn shaft(out: &mut Vec<Instance>, foot: Vec3, turn: Quat, top: f32, [clustered, capital, stands]: [bool; 3], stone: u32) {
    let color = hex(stone);
    let shape = if clustered { Pier } else { Buttress };
    let (head, tall) = if capital { (Capital, 0.88) } else { (ButtressHead, 3.2) };
    // 낮은 벽에서는 머리를 줄인다.
    let long = top - foot.y;
    let squat = (long / tall / 2.0).min(1.0);
    let shaft = long - tall * squat;
    // 매끈한 다발기둥은 늘여도 티가 나지 않아, 높은 벽에서는 길게 이어 삼각형을 아낀다.
    let count = (shaft / if clustered && shaft > 15.0 { 9.0 } else { 3.0 }).round().max(1.0);
    for n in 0..count as u32 {
        put(out, shape, foot + Vec3::Y * n as f32 * shaft / count, turn, Vec3::new(1.0, shaft / count / 3.0, 1.0), color, PLAIN);
    }
    put(out, head, foot.with_y(top - tall * squat), turn, Vec3::new(1.0, squat, 1.0), color, PLAIN);
    if stands {
        put(out, Plinth, foot, turn, Vec3::ONE, color, PLAIN);
    }
}

/// 까치발 아치띠. `from`에서 `to`까지고, 윗면이 `at`의 높이다.
pub fn band(out: &mut Vec<Instance>, from: Vec3, to: Vec3, turn: Quat, stone: u32) {
    row(out, Corbel, from - Vec3::Y * 1.04, to - Vec3::Y * 1.04, turn, stone);
}

/// 너비 2짜리를 `from`에서 `to`까지 잇는다.
pub fn row(out: &mut Vec<Instance>, shape: Shape, from: Vec3, to: Vec3, turn: Quat, stone: u32) {
    let count = (from.distance(to) / 2.0).round().max(1.0);
    for n in 0..count as u32 {
        put(out, shape, from.lerp(to, (n as f32 + 0.5) / count), turn, Vec3::new(from.distance(to) / count / 2.0, 1.0, 1.0), hex(stone), PLAIN);
    }
}

/// 슬레이트 지붕. `foot`은 처마의 가운데다.
pub fn roof(out: &mut Vec<Instance>, foot: Vec3, wide: f32, tall: f32, color: u32) {
    put(out, Spire, foot, Quat::IDENTITY, Vec3::new(wide / 2.0, tall / 2.6, wide / 2.0), hex(color), PLAIN);
}

/// 벽등. `at`은 벽의 자리이고, 기둥에 달면 `proud`만큼 나온다. 가까이 이미 있으면 달지 않는다.
pub fn lamp(out: &mut Vec<Instance>, at: Vec3, turn: Quat, proud: f32, color: u32) {
    let (wall, at) = (at, at + turn * Vec3::Z * proud);
    if out.iter().any(|i| i.shape == Sconce as u32 && i.model.w_axis.truncate().distance(at) < 4.0) {
        return;
    }
    put(out, Sconce, at, turn, Vec3::splat(1.25), Vec3::ONE, PLAIN);
    let fire = at + turn * Vec3::Z * 0.57 + Vec3::Y * 0.03;
    Rig { material: GLOW, ..Rig::new(out, fire, turn) }.turned(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::new(0.24, 0.36, 0.24), hex(color) * 0.95);
    let halo = (hex(color), 0.16);
    fx::light(out, Box, fire, Quat::IDENTITY, Vec3::splat(3.0), halo, (SPRITE, forms::tinted(0, 0, 0.0)));
    // 벽에 고인 불빛. 벽돌이 되비친 빛이라 벽돌의 빛깔을 띤다. 기둥 앞에 놓으면 기둥의 윤곽이 지워진다.
    let pool = (hex(color) * Vec3::new(0.90, 0.70, 0.62), 0.6);
    fx::light(out, Box, wall + turn * Vec3::Z * 0.06, turn * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(6.0, 0.01, 6.0), pool, (RUNE, forms::tinted(3, 0, 0.0)));
}

/// 벽에 붙는 볼거리 하나. `low..high`의 빈 벽에 들어가면 놓고 차지한 위 끝을 돌려준다.
fn piece(out: &mut Vec<Instance>, style: &Style, shape: Shape, foot: Vec3, turn: Quat, [low, high]: [f32; 2], n: usize) -> Option<f32> {
    let [from, to] = reach(shape as u32)?;
    let tall = to.y - from.y;
    let most = match shape {
        Lancet => 1.3,
        Loops => 1.25,
        _ => 1.1,
    };
    let size = ((high - low) / tall).min(most);
    if size < 0.8 {
        return None;
    }
    let at = foot.with_y(low - from.y * size);
    let (scale, stone) = (Vec3::splat(size), hex(style.stone));
    let color = hex(style.panes[n % 2]);
    match shape {
        Pennon => banner(out, at, turn, 2.75 * size, hex(style.cloths[n % 2])),
        Sconce => lamp(out, at, turn, 0.0, style.lamp),
        _ => {
            // 폭이 늘 같아야 버팀벽 사이에 맞는다.
            let scale = if shape == Lancet { Vec3::new(size.min(1.08), size, 1.0) } else { scale };
            put(out, shape, at, turn, scale, stone, PLAIN);
            let pane = match shape {
                Lancet => (LancetGlass, color),
                Loops => (LoopsGlass, color),
                Oriel => (OrielGlass, color),
                // 장미창은 제 빛깔을 지닌다.
                Rose => (RoseGlass, Vec3::splat(0.42).lerp(color, 0.35)),
                _ => return Some(low + tall * size),
            };
            put(out, pane.0, at, turn, scale, pane.1, GLOW);
        }
    }
    Some(low + tall * size)
}

/// 방의 북쪽을 막은 벽. 하늘로 트인 방에는 없다.
pub fn north_wall(level: &Level, [west, east]: [f32; 2]) -> Option<&Block> {
    level.blocks.iter().find(|b| b.look == Look::Prop && b.center.x == (west + east) / 2.0 && b.half.x > (east - west) / 2.0 && b.center.z < 0.0)
}

/// 한 방의 벽들. 북쪽 벽을 먼저 짓고, 화면에 보이는 나머지 높은 벽을 잇는다.
pub(super) fn build(out: &mut Vec<Instance>, level: &Level, floor: &Floor, room: usize, near: &mut Near) {
    let style = style(floor.place);
    let [west, east] = floor.span(room);
    let [north, south] = level.deep(room);
    let wall = north_wall(level, [west, east]);
    let arena = floor.boss.as_ref().is_some_and(|b| floor.room(b.home) == room);
    // 문 뒤에 기둥이 서면 문의 윤곽이 묻힌다. 문 위의 창은 괜찮다.
    near.busy.extend(Spots::doors(floor).into_iter().flat_map(|d| [Vec3::new(1.0, 3.6, 4.0), Vec3::new(4.0, 3.6, 1.0)].map(|half| Bounds::of(d, half))));
    let mut faces = vec![];
    if let Some(wall) = wall {
        let (z, top) = (wall.center.z + wall.half.z, wall.center.y + wall.half.y);
        if top >= 6.0 {
            faces.push((Vec3::new(west, 0.0, z), Vec3::Z, east - west, top, true));
            row(out, Crenel, Vec3::new(west, top, z - 0.5), Vec3::new(east, top, z - 0.5), Quat::IDENTITY, style.stone);
        }
    } else if floor.place == Place::Throne || arena {
        arcade(out, style, [west, east]);
    }
    for (face, _) in near.solid.iter().filter(|(b, still)| *still && b.high.y - b.low.y > 6.0) {
        for way in [Vec3::Z, Vec3::X, Vec3::NEG_X] {
            let side = way.cross(Vec3::Y).abs();
            let plane = (if way.x + way.z > 0.0 { face.high } else { face.low }) * way.abs();
            let (from, to) = (face.low.max(Vec3::new(west, 0.0, north)).dot(side), face.high.min(Vec3::new(east, 0.0, south)).dot(side));
            let foot = (plane + side * if way == Vec3::X { to } else { from }).with_y(face.low.y);
            let inside = plane + way * 0.5 + side * from.midpoint(to);
            let open = (west..east).contains(&inside.x) && (north..south).contains(&inside.z) && seen(&floor.zones, &column(inside, way, 0.9), inside, way);
            // 북쪽 벽은 위에서 이미 담았다.
            if to - from > 4.0 && open && faces.iter().all(|f| f.1 != way || (f.0 - foot).dot(way).abs() > 0.1 || way != Vec3::Z || f.3 != face.high.y) {
                faces.push((foot, way, to - from, face.high.y, false));
            }
        }
    }
    for (n, (foot, way, long, top, crowned)) in faces.into_iter().enumerate() {
        bays(out, style, near, foot, way, [long, top], crowned, n);
    }
}

/// `foot`에서 오른쪽으로 `long`만큼 뻗은 벽 하나: 버팀벽, 아치띠, 칸마다의 창. `crowned`는 성가퀴를 얹어 걸을 수 없는 벽이다.
fn bays(out: &mut Vec<Instance>, style: &Style, near: &mut Near, foot: Vec3, way: Vec3, [long, top]: [f32; 2], crowned: bool, wall: usize) {
    let turn = Quat::from_rotation_y(way.x.atan2(way.z));
    let at = |x: f32, y: f32| (foot + turn * Vec3::X * x).with_y(y);
    let base = foot.y;
    let count = ((long - 2.0) / style.step).round().max(1.0);
    let step = (long - 2.0) / count;
    let clear = |near: &Near, x: f32, wide: f32, [low, high]: [f32; 2]| near.gaps(at(x, 0.0), way, wide, [low, high], 0.0).iter().any(|g| g[0] <= low + 0.01 && g[1] >= high - 0.01);
    // 바닥에 선 기둥, 창, 까치발에 얹혀 문이나 안내판 위에서 시작하는 기둥의 차례다. 뒤의 것은 남은 자리에만 놓는다.
    for hung in [false, true] {
        let first = out.len();
        for n in 0..=count as u32 {
            let x = 1.0 + n as f32 * step;
            // 안내판이나 과녁 뒤에 서면 윤곽이 섞인다. 조금 비켜서도 안 되면 빈 높이에만 세운다.
            let runs = |x: f32| near.runs(at(x, 0.0), way, [base, top]);
            let whole = |x: f32| runs(x).iter().any(|g| g[1] == top && near.stands(at(x, g[0]), way));
            let x = [0.0, 0.7, -0.7, 1.4, -1.4].map(|by| x + by).into_iter().filter(|x| (0.7..long - 0.7).contains(x)).find(|x| whole(*x)).unwrap_or(x);
            for [low, high] in runs(x).into_iter().filter(|g| near.stands(at(x, g[0]), way) != hung) {
                // 모퉁이나 이미 세운 기둥 옆에 겹쳐 세우지 않는다.
                if out.iter().any(|i| [Buttress as u32, Pier as u32].contains(&i.shape) && (low - 1.0..high).contains(&i.model.w_axis.y) && i.model.w_axis.truncate().distance(at(x, i.model.w_axis.y)) < 3.0) {
                    continue;
                }
                if hung {
                    put(out, Corbel, at(x, low), turn, Vec3::new(0.68, 1.0, 1.3), hex(style.stone), PLAIN);
                }
                let done = high == top;
                let (low, high) = (if hung { low + 1.0 } else { low }, if done { top - 1.0 } else { high - 0.2 });
                shaft(out, at(x, low), turn, high, [style.clustered, style.clustered && done, !hung], style.stone);
                if crowned && done && n % 2 == 1 && !style.clustered && high - low > 4.0 {
                    put(out, Gargoyle, at(x, top - 0.75), turn, Vec3::ONE, hex(style.stone), PLAIN);
                } else if !hung && n % 2 == 1 && style.clustered && clear(near, x, 0.4, [low + 2.9, low + 4.6]) {
                    lamp(out, at(x, low + 3.7), turn, 0.44, style.lamp);
                }
            }
        }
        near.decor.extend(out[first..].iter().filter_map(bulk));
        if hung {
            break;
        }
        // 걷는 단의 끝에 두르면 딛고 설 턱으로 보인다.
        if crowned && (0..(long / 2.0) as u32).all(|n| clear(near, 1.0 + n as f32 * 2.0, 0.95, [top - 1.3, top])) {
            band(out, at(0.0, top), at(long, top), turn, style.stone);
        }
        for n in 0..count as usize {
            let x = 1.0 + (n as f32 + 0.5) * step;
            // 볼거리는 다섯 칸에 하나, 짧은 벽에서는 가운데 칸에 놓는다.
            let feature = n % 5 == (count as usize / 2).min(2);
            // 넓은 것은 자리도 넓게 비어 있어야 한다.
            let shapes = [(2.6, feature.then(|| style.feature[(n / 5 + wall) % style.feature.len()])), (1.8, Some(style.bays[(n + wall) % style.bays.len()])), (1.6, Some(Loops)), (0.4, Some(Sconce))];
            // 가운데가 막혔으면 칸 안에서 비켜 놓는다. 높은 벽에서는 화면 밖의 높은 창보다 비켜 낸 낮은 창이 낫다.
            let sides = [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4].map(|by| x + by);
            let lowest = sides.iter().flat_map(|x| near.gaps(at(*x, 0.0), way, 1.6, [base, top - 1.1], super::HEADROOM - 0.1)).filter(|g| g[1] - g[0] > 2.9).map(|g| g[0]).fold(f32::INFINITY, f32::min);
            let places: Vec<_> = shapes.into_iter().filter_map(|(wide, shape)| Some((wide, shape?))).flat_map(|(wide, shape)| sides.map(|x| (wide, shape, x))).filter(|(wide, _, x)| (*wide..long - wide).contains(x)).collect();
            let low = places.iter().filter(|p| p.1 != Sconce).map(|p| (p, lowest + 3.0));
            for (&(wide, shape, x), most) in low.chain(places.iter().map(|p| (p, f32::INFINITY))) {
                if !stack(out, style, near, shape, at(x, 0.0), turn, wide, [base, most, top - 1.1], n) {
                    continue;
                }
                if shape == Rose && style.step > 10.0 {
                    // 넓은 칸의 장미창은 양옆에 깃발을 거느린다.
                    for side in [x - 4.0, x + 4.0] {
                        stack(out, style, near, Pennon, at(side, 0.0), turn, 1.2, [base, top, top - 1.1], n);
                    }
                }
                break;
            }
        }
    }
}

/// 빈 높이마다 밑에서부터 같은 것을 되풀이해 쌓는다. 높은 벽도 가운데가 비지 않는다. 첫째는 `most`보다 낮은 자리에서 시작한다. 하나라도 놓았으면 참이다.
fn stack(out: &mut Vec<Instance>, style: &Style, near: &mut Near, shape: Shape, foot: Vec3, turn: Quat, wide: f32, [low, most, high]: [f32; 3], n: usize) -> bool {
    let first = out.len();
    let mut bare = true;
    for [mut low, high] in near.gaps(foot, turn * Vec3::Z, wide, [low, high], super::HEADROOM - 0.1) {
        // 색유리는 앞에 놓인 동전과 톱니를 묻어 버린다.
        let lost = |low: f32, high: f32| shape == Rose && near.small.iter().any(|b| b.wide(Vec3::new(4.5, 0.0, 4.5) + (turn * Vec3::Z).abs() * 8.0).over(&Bounds::of(foot, Vec3::ZERO)) && b.high.y > low - 1.5 && b.low.y < high + 1.5);
        // 석상과 내민창은 위로 되풀이하지 않고 창으로 잇는다.
        let shape = |bare: bool| if !bare && matches!(shape, Niche | Oriel) { Loops } else { shape };
        while (!bare || low < most) && !lost(low, high.min(low + 5.3)) && let Some(end) = piece(out, style, shape(bare), foot, turn, [low + 0.1, high], n) {
            bare = false;
            low = (end + 1.2).max(low + 6.5);
        }
    }
    near.decor.extend(out[first..].iter().filter_map(bulk));
    !bare
}

/// 북쪽이 하늘로 트인 방에 서는 아치 회랑. 난간 너머에 있어 무대를 가리지 않는다.
fn arcade(out: &mut Vec<Instance>, style: &Style, [west, east]: [f32; 2]) {
    const SPRING: f32 = 4.2;
    let count = ((east - west) / 9.0).round();
    let step = (east - west) / count;
    for n in 0..=count as u32 {
        let foot = Vec3::new(west + n as f32 * step, -1.0, -8.75);
        pillar(out, foot, Quat::IDENTITY, SPRING, true, style.stone);
        if (n as f32) < count {
            put(out, Arcade, (foot + Vec3::X * step / 2.0).with_y(SPRING), Quat::IDENTITY, Vec3::new(step / 8.0, 1.0, 1.0), hex(style.stone), PLAIN);
        }
    }
    // 들어서는 쪽의 첫 칸은 벽으로 막고 색유리 창을 낸다. 허공에 뜬 회랑이 아니라 성당의 끝으로 보인다.
    let bay = Vec3::new(west + step / 2.0, 0.0, -9.0);
    let half = Vec3::X * (step / 2.0 - 0.5);
    let mut wall = Rig { material: BRICK, ..Rig::new(out, bay, Quat::IDENTITY) };
    wall.turned(Box, Vec3::Y * (SPRING - 2.0) / 2.0, Quat::IDENTITY, Vec3::new(half.x * 2.0, SPRING + 2.0, 0.5), hex(crate::throne::THEME.wall.1));
    let face = bay + Vec3::Z * 0.25;
    band(out, face - half + Vec3::Y * SPRING, face + half + Vec3::Y * SPRING, Quat::IDENTITY, style.stone);
    for (side, color) in [(-1.0, 0xff9a6a), (1.0, 0x8fb4ff)] {
        window(out, face + Vec3::new(side * 1.9, 1.4, 0.0), Quat::IDENTITY, [1.5, 3.0], style.stone, Some(hex(color)));
    }
}

/// 북쪽 벽 말고도 화면에 보이는 벽, 문 뒤, 천장, 벽 밑에 드문드문 놓는다.
pub(super) fn dress(out: &mut Vec<Instance>, spots: &Spots, place: Place) {
    let style = style(place);
    let mut marks: Vec<Vec3> = vec![];
    let vast = (spots.walls.len() as f32 / 110.0).max(1.0).sqrt();
    for (n, s) in spots.walls.iter().enumerate() {
        let rest = (6.0 + s.roll(70) * 3.0) * vast;
        if s.high < 1.9 || marks.iter().any(|m| m.distance(s.at) < rest) {
            continue;
        }
        let order: &[Shape] = match s.roll(71) {
            _ if s.high < 2.9 => &[Sconce],
            r if r < 0.30 => &[Lancet, Loops, Pennon],
            r if r < 0.50 => &[Niche, Loops, Pennon],
            r if r < 0.72 => &[Loops, Pennon],
            _ => &[Pennon, Sconce],
        };
        // 놓을 것의 폭만큼 비어 있는 높이. 벽의 자리는 양옆 0.9m까지 비어 있어, 넓은 것은 옆자리도 본다.
        let beside = |side: f32| {
            let next = |o: &&Spot| o.out == s.out && (o.at - s.at - s.turn() * Vec3::X * side * 2.0).with_y(0.0).length() < 0.3 && o.at.y < s.at.y + 0.1;
            spots.walls.iter().filter(next).map(|o| o.at.y + o.high - s.at.y).fold(0.0, f32::max)
        };
        let free = |half: f32| if half <= 0.9 { s.high } else { s.high.min(beside(-1.0)).min(beside(1.0)) };
        for &shape in order {
            if shape == Niche && super::alike(out, shape, s.at) {
                continue;
            }
            let [_, to] = reach(shape as u32).expect("건축 모형이다");
            let end = piece(out, style, shape, s.at, s.turn(), [s.at.y + 0.1, s.at.y + (free(to.x) - 0.7).min(if shape == Sconce { 1.6 } else { 9.0 })], n);
            if let Some(end) = end {
                // 높은 창의 바로 위 칸도 비운다.
                marks.extend([s.at, s.at.with_y(end)]);
                break;
            }
        }
    }
    if place == Place::Heart {
        ruins(out, &spots.feet);
    }
    let mut hung: Vec<Vec3> = vec![];
    for s in spots.roofs.iter().filter(|s| matches!(place, Place::Clock | Place::Heart | Place::Rooms) && s.high > 2.4) {
        let ring = s.at - Vec3::Y * 1.7;
        if hung.iter().any(|h| h.distance(s.at) < 13.0) || spots.prizes.iter().any(|p| p.distance(ring) < 2.2) {
            continue;
        }
        hung.push(s.at);
        put(out, Chandelier, s.at, s.spin(), Vec3::ONE, Vec3::ONE, PLAIN);
        put(out, Flames, s.at, s.spin(), Vec3::ONE, hex(style.lamp), GLOW);
    }
}

/// 벽 앞에 선 문의 뒤에 내리닫이 쇠창살이 걸린 문틀을 두른다.
pub(super) fn gates(out: &mut Vec<Instance>, near: &Near, doors: &[Vec3], place: Place) {
    for &door in doors {
        for way in [Vec3::Z, Vec3::X, Vec3::NEG_X] {
            // 문의 발치에서 벽을 찾는다.
            let hit = near.solid.iter().filter(|(b, still)| *still && b.holds(door + Vec3::Y * 2.0 - way * 2.4, 0.0) && !b.holds(door + Vec3::Y * 2.0, 0.0) && b.high.y > door.y + 4.6);
            let Some(face) = hit.map(|(b, _)| if way.x + way.z > 0.0 { b.high.dot(way) } else { -b.low.dot(-way) }).min_by(f32::total_cmp) else { continue };
            let foot = door + way * (face - door.dot(way));
            let front = column(foot, way, 1.6);
            if near.solid.iter().any(|(b, _)| b.over(&front) && b.low.y < door.y + 4.4 && b.high.y > door.y + 0.3) {
                continue;
            }
            let tall = near.solid.iter().filter(|(b, _)| b.holds(foot + Vec3::Y * 2.0 - way * 0.1, 0.0)).map(|(b, _)| b.high.y - door.y).fold(4.6, f32::max).min(5.3);
            let turn = Quat::from_rotation_y(way.x.atan2(way.z));
            put(out, Gate, foot, turn, Vec3::new(1.0, tall / 5.3, 1.0), hex(style(place).stone), PLAIN);
            break;
        }
    }
}

/// 심장의 허공에 선 부러진 아치. `foot`은 기둥의 밑이다.
pub fn ruin(out: &mut Vec<Instance>, foot: Vec3, tall: f32, luck: f32) {
    let turn = Quat::from_rotation_y(if luck < 0.5 { 0.0 } else { PI });
    put(out, Ruin, foot, turn * Quat::from_rotation_z((luck - 0.5) * 0.1), Vec3::new(1.5, tall / 5.3, 1.5), hex(style(Place::Heart).stone) * 0.8, PLAIN);
}

/// 벽 밑에 기대 선 부러진 아치. 심장에만 있다.
fn ruins(out: &mut Vec<Instance>, feet: &[Spot]) {
    let mut last: Vec<Vec3> = vec![];
    for s in feet.iter().filter(|s| s.high > 4.6) {
        let side = s.out.cross(Vec3::Y);
        let room = [-1.0, 1.0, 2.0].iter().all(|x| feet.iter().any(|f| f.out == s.out && f.high > 4.6 && f.at.distance(s.at - side * *x) < 0.6));
        if room && last.iter().all(|l| l.distance(s.at) > 24.0) {
            last.push(s.at);
            put(out, Ruin, s.at + s.out * 0.5, s.turn(), Vec3::splat(0.85), hex(style(Place::Heart).stone), PLAIN);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 자리를 재는 표가 모형과 다르면 창이 안내판이나 발판을 뚫고 나온다.
    #[test]
    fn the_table_holds_every_model() {
        let meshes = crate::shapes::build();
        for shape in Lancet as u32..=Arcade as u32 {
            let [low, high] = reach(shape).unwrap();
            let part = &meshes.vertices[meshes.ranges[shape as usize].start as usize..meshes.ranges[shape as usize].end as usize];
            let far = part.iter().fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |f, v| [f[0].min(v.position), f[1].max(v.position)]);
            assert!(far[0].cmpge(low - 0.001).all() && far[1].cmple(high).all(), "{} 모형이 표보다 크다: {far:?}", shape - Lancet as u32);
            assert!((high - far[1]).max_element() < 0.15, "{} 표가 너무 크다: {far:?}", shape - Lancet as u32);
        }
        assert!(reach(Relics as u32).is_none());
    }
}
