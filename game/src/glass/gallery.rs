//! 방0 "높은 회랑"의 모습. 자리와 규칙은 `sim::glass::gallery`, 모형은 `assets/scans/gla_gallery.py`가 정한다.

use std::sync::LazyLock;

use glam::{Quat, Vec3};
use sim::World;
use sim::level::Switch;
use sim::glass::gallery::{ARCH, BALCONY, BARS, CORNER, CUT, FOOT, HALF, HALL, HIGH, INNER, LATTICE, LIFT, NORTH, OPEN, PAIRS, RAMP, STAIR, STEP, STRIP, TALL, WALL, at, edges, group, height, moon, standing};
use sim::glass::{tale, AXIS, GALLERY, ROSE, beside, spot, turn};

use super::{bay, beam, boards, facing, glass, heap, pool, props, rail, round, tangent, wreck};
use crate::crystal::light::{MOONLIGHT, ray};
use crate::devices;
use crate::fx;
use crate::hall::{Lamp, Mood};
use crate::models::{hex, instance, random};
use crate::render::{Instance, PLAIN, SOFT, STONE};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{HISS, IRON, Note, TAIKO, WOOD};

/// 이 방의 모형. 차례는 `Shape`의 제 칸과 같다.
pub const PARTS: &[(Shape, &str)] = &[(GalArch, "GalArch"), (GalBar, "GalBar"), (GalHooks, "GalHooks"), (GalBack0, "GalBack0"), (GalBack1, "GalBack1"), (GalFoot, "GalFoot"), (GalFront, "GalFront"), (GalBase, "GalBase")];

/// 홀의 끝에 선 장미창의 가운데와 반지름. 장미창 방의 것과 같은 창을 안쪽에서 본다.
const WINDOW: (Vec3, f32) = (Vec3::new(-236.9, 28.0, 0.0), 7.5);
/// 홀의 바닥과 서쪽 끝.
const NAVE: f32 = 16.0;
const WEST: f32 = -322.4;
/// 그 창을 지난 달빛이 물드는 빛깔: 푸른 유리, 포도줏빛, 풀빛, 금빛.
const STAIN: [u32; 4] = [0x3d6fd0, 0xb0485a, 0x4fa07a, 0xd0a04a];

/// 무거운 걸음 하나의 너비.
const PACE: f32 = 1.25;

/// 두 비탈의 바깥벽. 거울 뒤의 칸은 창이라야 달빛이 든다. 남북이 같지 않게 무너진 데를 따로 둔다.
fn kind(a: f32) -> Option<usize> {
    let phi = (180.0 - a).abs();
    let north = a < 180.0;
    match phi as u32 {
        0..=8 | 165..=180 => None,
        37 | 97 | 67 | 127 => Some(0),
        142 if north => Some(0),
        82 if north => Some(2),
        52 | 112 if !north => Some(2),
        _ => Some(1),
    }
}

fn ramp(side: f32, r: f32, [from, to]: [f32; 2]) -> Vec<Vec3> {
    let count = ((to - from) / 4.0).ceil() as u32;
    (0..=count).map(|k| at(side, from + (to - from) * k as f32 / count as f32, r, 0.0)).collect()
}

/// 난간길의 호.
fn ring(r: f32, [from, to]: [f32; 2], y: f32) -> Vec<Vec3> {
    let count = ((to - from).abs() / 4.0).ceil() as u32;
    (0..=count).map(|k| spot(GALLERY, r, from + (to - from) * k as f32 / count as f32, y)).collect()
}

/// 움직이지 않는 것.
pub fn decor(out: &mut Vec<Instance>) {
    let axis = AXIS[GALLERY];
    // 서쪽 회랑: 널길과 양옆의 벽
    let mut hall = HALL.clone();
    hall.insert(0, hall[0] - (hall[1] - hall[0]).normalize() * 3.0);
    boards(out, &hall, 2.7);
    for (side, end, kinds) in [(2.7, 3, [1, 0, 1, 2, 1, 0]), (-2.7, 5, [0, 1, 2, 1, 0, 1])] {
        for (n, (at, dir)) in super::along(&beside(&hall[..hall.len() - end], side), 4.1).into_iter().enumerate() {
            bay(out, kinds[n % 6], at, -dir.cross(Vec3::Y) * side.signum(), 1.0);
        }
    }
    // 두 비탈과 바깥벽, 우물 쪽 격자
    round(out, axis, WALL[0], |a| height((180.0 - a).abs()), kind);
    boards(out, &ring((CORNER[0][0] + CORNER[0][1]) / 2.0, CORNER[1], 17.97), (CORNER[0][1] - CORNER[0][0]) / 2.0);
    for side in [1.0, -1.0] {
        // 널은 바깥벽까지 닿는다. 규칙의 비탈보다 바깥으로 0.4 넓다.
        boards(out, &ramp(side, RAMP + 0.2, [0.0, 180.0]), HALF + 0.24);
        let count = 21;
        for k in 0..count {
            let phi = OPEN + (176.0 - OPEN) * (k as f32 + 0.5) / count as f32;
            put(out, GlaGrille, at(side, phi, LATTICE[0], 0.0), tangent(180.0 - side * phi), Vec3::new(1.0, if random(k * 7) < 0.2 { 0.985 } else { 1.0 }, 1.0));
            if k % 4 == 0 {
                let post = at(side, OPEN + (176.0 - OPEN) * k as f32 / count as f32, LATTICE[0], 0.0);
                beam(out, post - Vec3::Y * 0.5, post + Vec3::Y * (LATTICE[1] + 0.2), 0.8);
            }
            if k % 4 == 1 && PAIRS.iter().all(|p| (p[2] - phi).abs() > 14.0) {
                // 담쟁이가 밑에서 감아 오른다. 빛추 앞은 비운다.
                put(out, VilIvy, at(side, phi, LATTICE[0] - 0.05, 0.1), tangent(180.0 - side * phi), Vec3::splat(0.9 + 0.5 * random(k + 9)));
            }
        }
        // 비탈을 받치는 까치발. 바깥벽에서 나온다.
        for k in 1..12 {
            let phi = 15.0 * k as f32;
            beam(out, at(side, phi, WALL[0] + 0.2, -0.45), at(side, phi, LATTICE[0] - 0.1, -0.45), 1.0);
            beam(out, at(side, phi, WALL[0], -3.4), at(side, phi, LATTICE[0] + 1.2, -0.6), 0.9);
        }
        // 무너져 뼈만 남은 지붕의 서까래. 가운데는 하늘이다.
        for k in 1..11 {
            let phi = 15.0 * k as f32;
            let long = [3.4, 6.8, 2.2, 7.6, 5.0][k as usize % 5];
            beam(out, at(side, phi, WALL[0], 10.6), at(side, phi, WALL[0] - long, 10.6 + long * 0.55), 1.0);
        }
    }
    let low = ring(LATTICE[0], [180.0 - OPEN, 180.0 + OPEN], 18.0);
    rail(out, &low);
    // 물이 마른 빛우물. 벽이 비탈의 널 바로 밑에서 시작해 바닥까지 이어지고 바닥에 빗물이 고였다.
    for n in 0..2 {
        round(out, axis, LATTICE[0] + 0.3, |a| height((180.0 - a).abs()) - 11.3 - 11.0 * n as f32, |a| Some(usize::from((a as u32 / 15 + n) % 4 != 0)));
    }
    // 밖에서 보이는 겉낯. 안쪽의 창과 같은 칸에 창이 나 있고, 밑동은 땅까지 내려간다. 회랑과 홍예의 널 위로는 솟지 않는다.
    for k in 0..24 {
        let a = 15.0 * k as f32 - 172.5;
        let from = height((180.0 - a.rem_euclid(360.0)).abs());
        for n in 0..3 {
            put(out, GalFoot, axis.with_y(from - 0.6 - 11.6 * n as f32), turn(a), Vec3::ONE);
        }
        if let Some(kind @ 0..=1) = kind(a.rem_euclid(360.0)) {
            put(out, [GalBack0, GalBack1][kind], axis.with_y(from), turn(a), Vec3::ONE);
        }
    }
    pool(out, axis - Vec3::Y * 4.0, LATTICE[0] + 0.5);
    // 유리막과 창살 위를 막은 돌
    for side in [1.0, -1.0] {
        for [glass, _, _, gate] in PAIRS {
            for phi in [glass, gate] {
                put(out, GlaLintel, at(side, phi, (LATTICE[0] + WALL[0]) / 2.0, HIGH), turn(180.0 - side * phi), Vec3::ONE);
            }
        }
    }
    // 동쪽 홍예와 발코니
    put(out, GalArch, spot(GALLERY, (WALL[0] + WALL[1]) / 2.0 - 0.4, 0.0, 21.0), turn(90.0), Vec3::ONE);
    put(out, GlaGrille, spot(GALLERY, LATTICE[0], 0.0, 21.0), tangent(0.0), Vec3::new(1.2, 1.0, 1.0));
    boards(out, &ring(14.6, [-10.0, 10.0], 21.0), 2.7);
    let wide = |a: [f32; 2], outer: f32| (ring((16.9 + outer) / 2.0, a, 21.0), (outer - 16.9) / 2.0);
    for (road, half) in [wide([-34.0, CUT[0]], BALCONY[1]), wide(CUT, STRIP), wide([CUT[1], NORTH + 5.0], BALCONY[1])] {
        boards(out, &road, half);
        props(out, &road, half, 5.0, -14.0);
    }
    let panels = ((TALL + 32.0) / 4.4).round();
    for k in 0..panels as u32 {
        let a = -32.0 + (TALL + 32.0) * (k as f32 + 0.5) / panels;
        put(out, GlaGrille, spot(GALLERY, BALCONY[1], a, 21.0), tangent(a), Vec3::ONE);
    }
    for k in 0..3 {
        let a = ARCH[0] + (ARCH[1] - ARCH[0]) * (k as f32 + 0.5) / 3.0;
        put(out, GlaGrille, spot(GALLERY, (WALL[0] + WALL[1]) / 2.0, a, 21.0), tangent(a), Vec3::new(0.8, 5.0 / 7.0, 1.0));
    }
    put(out, GlaLintel, spot(GALLERY, 19.0, BARS, 21.0 + HIGH), turn(BARS), Vec3::ONE);
    put(out, GalHooks, bolt(), turn(BARS), Vec3::ONE);
    // 돌아온 층계는 홀의 서쪽 끝으로 내려간다.
    boards(out, &STAIR, STEP);
    boards(out, &[FOOT - Vec3::X * 1.2, FOOT + Vec3::X * 2.8], 2.4);
    props(out, &STAIR, STEP, 3.4, -14.0);
    props(out, &[FOOT - Vec3::X * 1.0, FOOT + Vec3::X * 2.6], 2.3, 2.8, -14.0);
    edges().iter().for_each(|road| rail(out, road));
    // 비를 맞는 바깥벽을 타고 오른 담쟁이
    for (k, (a, up, size)) in [(23.0, 0.2, 1.7), (31.0, 1.4, 1.2), (46.0, 0.1, 1.9), (60.0, 0.6, 1.5), (70.0, 0.0, 1.8), (-24.0, 0.3, 1.5), (-37.0, 0.0, 1.9)].into_iter().enumerate() {
        put(out, VilIvy, spot(GALLERY, WALL[1] + 0.25, a, 21.0 + up), tangent(a), Vec3::new(if k % 2 == 0 { size } else { -size }, size, 1.0));
    }
    // 창 밑에 떨어진 조각
    for (n, (side, phi)) in [(1.0, 38.5), (-1.0, 66.0), (1.0, 125.0), (-1.0, 98.0), (1.0, 69.0)].into_iter().enumerate() {
        heap(out, n, at(side, phi, 15.4, 0.0), turn(phi * 3.0));
    }
}

/// 발코니에서 보이는 긴 홀과 꺼진 장미창. 옆방의 자리까지 뻗으므로 `surround`가 이 방에서만 놓는다. 무대의 그림을 진짜 자리로 옮겨 온 것이라 이긴 뒤의 무대와 어긋나지 않는다.
pub static HALL_BEYOND: LazyLock<Vec<Instance>> = LazyLock::new(|| {
    let mut all = vec![];
    crate::crystal::ballroom::decor(&mut all);
    let by = Vec3::new(-289.0, 16.0, 0.0) - sim::crystal::ballroom::CENTER;
    all.iter_mut().for_each(|i| i.model.w_axis += by.extend(0.0));
    // 창은 켜지고 꺼지므로 `rose`가 그린다. 여기에는 돌살만 남긴다.
    let old = |i: &Instance| [Rose as u32, RoseGlass as u32].contains(&i.shape);
    all.retain(|i| i.model.w_axis.x > -324.0 && !old(i));
    // 홀의 길이만 한 들보는 우물의 하늘까지 뻗으므로 서쪽 벽에서 자른다.
    for i in all.iter_mut().filter(|i| i.shape == Box as u32) {
        let (half, x) = (i.model.x_axis.x / 2.0, i.model.w_axis.x);
        if x - half < WEST {
            i.model.x_axis.x = x + half - WEST;
            i.model.w_axis.x = (x + half + WEST) / 2.0;
        }
    }
    // 홀의 바닥과 그 밑의 돌더미, 문이 난 서쪽 벽. 가운데가 허물어져 홀이 들여다보인다.
    put(&mut all, GalFront, Vec3::new(WEST - 0.6, NAVE, 0.0), facing(Vec3::NEG_X), Vec3::ONE);
    let long = -WEST - 236.0;
    all.push(instance(Box, Vec3::new(WEST + long / 2.0, NAVE - 15.03, 0.0), Quat::IDENTITY, Vec3::new(long, 30.0, 27.4), hex(0x9ea6a8).extend(1.0), STONE));
    for k in 0..10 {
        put(&mut all, GalBase, Vec3::new(WEST + 4.2 + 8.4 * k as f32, NAVE - 0.05, -14.0), facing(Vec3::NEG_Z), Vec3::ONE);
    }
    for k in 0..4 {
        put(&mut all, GalBase, Vec3::new(WEST - 0.4, NAVE - 0.05, -10.8 + 7.2 * k as f32), facing(Vec3::NEG_X), Vec3::new(7.2 / 8.4, 1.0, 1.0));
    }
    put(&mut all, GlaRose, WINDOW.0, facing(Vec3::NEG_X), Vec3::new(WINDOW.1, WINDOW.1, 4.0));
    // 장미창에서 홀의 북쪽 바깥벽을 따라와 발코니의 북문에 닿는 널다리
    let back = |a: f32, r: f32| spot(GALLERY, r, a, 21.0);
    let bridge = sim::glass::gallery::walk(&[back(NORTH + 4.0, 19.0), back(NORTH + 16.0, 20.5), back(NORTH + 18.0, 25.0), Vec3::new(-330.0, 21.0, -22.0), Vec3::new(-318.0, 21.0, -19.0), Vec3::new(-296.0, 21.0, -18.0), Vec3::new(-262.0, 21.0, -18.0)]);
    boards(&mut all, &bridge, 1.5);
    props(&mut all, &bridge, 1.5, 5.0, -14.0);
    [1.55, -1.55].into_iter().for_each(|side| rail(&mut all, &beside(&bridge[2..], side)));
    all
});

/// 빗장의 굴대. 창살의 안쪽 낯에 있다.
fn bolt() -> Vec3 {
    spot(GALLERY, 17.05, BARS, 22.35) - turn(BARS) * Vec3::Z * 0.42
}

/// 홀의 끝에 선 장미창. 장미창 방에서 켜기 전에는 꺼져 있고, 켜고 돌아오면 물든 달빛이 홀을 지나 발코니까지 든다.
pub fn rose(out: &mut Vec<Instance>, world: &World, time: f32) {
    if world.place() != sim::castle::Place::Glass || world.room() != Some(GALLERY) {
        return;
    }
    let lit = returned(world);
    let ((at, wide), rot) = (WINDOW, facing(Vec3::NEG_X));
    let size = Vec3::new(wide, wide, 4.0);
    let moon = if lit { 2.4 } else { 0.15 };
    glass(out, GlaRoseGlass, at, rot, size, moon, 0.97);
    glass(out, GlaRoseGlass, at + Vec3::X * 0.12, rot * Quat::from_rotation_z(std::f32::consts::PI / 12.0), size, moon * 0.7, 0.97);
    if !lit {
        return;
    }
    fx::sprite(out, at - Vec3::X * 0.6, 26.0, (MOONLIGHT, 0.18 + 0.02 * (time * 0.8).sin()), (0, 0.0, 0.0));
    for k in 0..12 {
        // 꽃잎마다 비껴 내려 홀의 바닥에 제 빛깔을 떨군다. 창에서 멀수록 넓게 번진다.
        let (sin, cos) = (std::f32::consts::TAU * (k as f32 + 0.5) / 12.0).sin_cos();
        let petal = at + Vec3::new(-0.3, sin, cos) * Vec3::new(1.0, wide * 0.6, wide * 0.6);
        let foot = Vec3::new(-279.0 - 13.0 * sin, NAVE + 0.12, cos * 6.6);
        let color = hex(STAIN[k % 4]);
        fx::floor(out, foot, 8.5, (color, 0.55), (3, 0.0));
        if k % 3 == 1 {
            ray(out, petal, foot, 2.4, 0.09, time + k as f32 * 3.0);
        }
    }
}

/// 켜진 빛추 `group`의 도르래에서 격자의 위 테를 타고 창살까지 가는 사슬.
fn hung(out: &mut Vec<Instance>, of: usize, wheel: Vec3) {
    let ends = PAIRS.iter().enumerate().flat_map(|(n, p)| [1.0, -1.0].map(|side| (n, p, side))).find(|&(n, _, side)| group(n, side) == of);
    let Some((_, [_, _, eye, gate], side)) = ends else { return };
    let top = |phi: f32| at(side, phi, LATTICE[0], LATTICE[1] + 0.25);
    let over = at(side, *gate, 14.2, HIGH + 4.1);
    for pair in [wheel, top(*eye), top(*gate), over].windows(2) {
        devices::cord(out, CordChain, pair[0], pair[1], 0.8);
    }
    // 몸통이 우물 쪽으로 나와 있어 격자의 밑동에 까치발로 붙들었다.
    let foot = wheel - Vec3::Y * 2.5;
    beam(out, at(side, *eye, LATTICE[0] + 0.2, 0.0), foot, 0.6);
    beam(out, at(side, *eye, LATTICE[0], 2.6), wheel - Vec3::Y * 0.2, 0.5);
}

/// 매 프레임 그리는 장치.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    // 먼저 지나간 이의 발자국. 널에 앉은 먼지가 걸음마다 같은 깊이로 눌렸다.
    let [from, to] = tale::PRINTS;
    for n in 0..((to - from) / PACE) as usize {
        let (at, go) = tale::print(from + n as f32 * PACE);
        let (side, hand) = (go.cross(Vec3::Y), if n % 2 == 0 { 1.0 } else { -1.0 });
        out.push(Instance { form: SOFT, ..instance(Cylinder, at + Vec3::Y * 0.02, facing(go), Vec3::new(3.0, 0.02, 3.2), hex(0x9a9284).extend(0.34), PLAIN) });
        // 밀려난 먼지가 둘레에 희끗하게 쌓이고, 눌린 속은 널이 짙게 드러났다.
        let foot = at + side * (hand * 0.34);
        out.push(Instance { form: SOFT, ..instance(Cylinder, foot + Vec3::Y * 0.03, facing(go), Vec3::new(1.05, 0.006, 1.5), hex(0xcfc6b4).extend(0.42), PLAIN) });
        for (k, (size, color)) in [(1.09, hex(0xd6cdbb).extend(0.18)), (1.0, hex(0x18110b).extend(0.72))].into_iter().enumerate() {
            out.push(instance(WellTread, foot + Vec3::Y * (0.04 + 0.006 * k as f32), facing(go), Vec3::new(hand * size, 1.0, size), color, PLAIN));
        }
    }
    for n in 0..PAIRS.len() {
        for side in [1.0, -1.0] {
            // 높은 창에서 거울로 비껴 드는 달빛. 창의 너비로 들어 거울에 모인다.
            let (pane, glass) = (moon(n, side), at(side, PAIRS[n][1], 15.4, 1.3));
            fx::sprite(out, pane, 3.4, (MOONLIGHT, 0.42), (0, 0.0, 0.0));
            for (up, strength) in [(1.0, 0.20), (0.0, 0.26), (-1.1, 0.16)] {
                ray(out, pane + Vec3::Y * up, glass, 0.30, strength, time + up);
            }
        }
    }
    for (n, [glass, _, _, _]) in PAIRS.into_iter().enumerate() {
        for side in [1.0, -1.0] {
            if !standing(world, n, side) {
                wreck(out, at(side, glass, (LATTICE[0] + WALL[0]) / 2.0, 0.0), turn(180.0 - side * glass), [2.2, HIGH]);
            }
        }
    }
    for g in &world.level.gates {
        let b = &world.level.blocks[g.block];
        put(out, GlaGrate, b.center - Vec3::Y * b.half.y, b.rot, Vec3::new(b.half.x / 2.2, 1.0, 1.0));
        // 돌아온 쪽의 창살은 벽 곁의 쇠추가 내려오며 사슬로 든다. 빗장은 그 전에 굴대에서 들린다.
        if g.group == INNER {
            let (pull, side) = (spot(GALLERY, 19.0, BARS, 21.0 + HIGH + 4.2), spot(GALLERY, 21.4, BARS, 21.0 + HIGH + 4.2) - turn(BARS) * Vec3::Z * 0.42);
            devices::cord(out, CordChain, pull, b.center + Vec3::Y * (b.half.y + 0.1), 0.8);
            devices::cord(out, CordChain, pull, side, 0.8);
            let weight = side - Vec3::Y * (1.2 + 5.2 * g.t);
            devices::cord(out, CordChain, side, weight, 0.8);
            put(out, GlaWeight, weight, b.rot, Vec3::splat(1.7));
            let bar = world.level.floor.as_ref().map_or(0, |f| f.glass.gallery.bar);
            let up = if world.level.group_on(INNER, world.tick) { 1.0 } else { ((bar as f32 + t) * f32::from(u8::from(bar > 0)) / LIFT as f32).min(1.0) };
            put(out, GalBar, bolt(), turn(BARS) * Quat::from_rotation_z(1.12 * sim::camera::smooth(up)), Vec3::ONE);
        }
    }
}

/// 스위치 `s`에 딸린 이 방의 그림. 쐐기(`Target`)와 물통(`Basin`)은 통째로 여기서 그린다. `age`는 켜진 뒤의 틱이고 꺼져 있으면 없다. `wheel`은 빛추에서만 오는, 사슬이 나가는 도르래의 자리다.
pub fn gear(out: &mut Vec<Instance>, _: &World, s: &Switch, _: Option<f32>, wheel: Option<Vec3>, _: f32) {
    if let Some(wheel) = wheel {
        hung(out, s.group, wheel);
    }
}

/// 이 방의 장치가 바꾸는 빛. 매 프레임 불리고, 방의 날씨에서 처음 값이 온다.
pub fn mood(world: &World, _: f32, mood: &mut Mood, glows: &mut Vec<Lamp>) {
    // 지붕이 뚫린 우물이라 하늘빛이 벽을 타고 내려온다.
    mood.low *= 1.7;
    mood.high *= 1.7;
    for n in 0..PAIRS.len() {
        for side in [1.0, -1.0] {
            glows.push(Lamp { at: moon(n, side).lerp(at(side, PAIRS[n][1], RAMP, 1.6), 0.5), radius: 7.5, color: MOONLIGHT * 5.0, seed: 0.0 });
        }
    }
    if returned(world) {
        glows.push(Lamp { at: Vec3::new(-319.0, 25.0, -5.0), radius: 24.0, color: hex(STAIN[0]).lerp(hex(STAIN[1]), 0.35) * 14.0, seed: 0.0 });
        glows.push(Lamp { at: Vec3::new(-286.0, 21.0, 0.0), radius: 26.0, color: hex(STAIN[3]).lerp(hex(STAIN[0]), 0.4) * 12.0, seed: 0.0 });
    }
}

/// 장미창을 켜고 돌아온 뒤인지.
fn returned(world: &World) -> bool {
    world.level.floor.as_ref().is_some_and(|f| f.visited[ROSE])
}

/// 방 밖에 보이는 것. `decor`와 달리 방의 자리에서 잘리지 않는다.
pub fn beyond(out: &mut Vec<Instance>) {
    out.extend(HALL_BEYOND.iter().cloned());
}

/// `Event::Cue(8 * (방 + 1) + n)`의 소리.
pub const SOUNDS: [super::Sound; 8] = [
    // 녹슨 굴대에서 빗장이 들린다.
    (0.45, &[Note::new(&WOOD, 0.0, 0.14, 150.0, 210.0, 0.8), Note::new(&IRON, 0.05, 0.16, 310.0, 360.0, 0.5), Note::new(&WOOD, 0.26, 0.14, 170.0, 250.0, 0.7), Note::new(&IRON, 0.55, 0.12, 520.0, 470.0, 0.5)]),
    // 풀려난 추가 내려오고 사슬이 감긴다.
    (0.50, &[Note::new(&TAIKO, 0.0, 0.30, 90.0, 55.0, 0.8), Note::new(&IRON, 0.10, 0.07, 480.0, 460.0, 0.4), Note::new(&IRON, 0.22, 0.07, 510.0, 490.0, 0.4), Note::new(&IRON, 0.34, 0.07, 490.0, 470.0, 0.4), Note::new(&HISS, 0.05, 0.5, 700.0, 500.0, 0.3)]),
    // 창살이 끝까지 올라 돌에 걸린다.
    (0.45, &[Note::new(&IRON, 0.0, 0.28, 240.0, 210.0, 0.9), Note::new(&TAIKO, 0.0, 0.22, 100.0, 62.0, 0.7), Note::new(&IRON, 0.09, 0.14, 560.0, 520.0, 0.3)]),
    super::QUIET,
    super::QUIET,
    super::QUIET,
    super::QUIET,
    super::QUIET,
];

/// `Event::Cue(8 * (방 + 1) + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    // 빗장의 굴대에서는 녹이, 멎은 창살 위의 돌에서는 부스러기가 떨어진다.
    match n {
        0 => fx::rubble(out, bolt(), age, (6, 0.04), 0x6a4a34, seed),
        2 => fx::rubble(out, at + Vec3::Y * 2.4, age, (12, 0.07), 0x8f8676, seed),
        _ => {}
    }
}

/// 사람이 디디는 이 방의 모형. 발밑에 그림이 있는지 재는 시험이 읽는다.
#[cfg(test)]
pub const FLOORS: &[Shape] = &[];

/// 길이 지나지만 `decor`에 발판이 없는 자리. 일부러 끊은 데와 `scene`이 그리는 움직이는 발판이다.
#[cfg(test)]
pub fn bare(_: Vec3) -> bool {
    false
}
