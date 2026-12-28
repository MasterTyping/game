//! 층마다 함께 쓰는 장치와 발판을 `assets/devices.glb`의 조각으로 짓는다. 크기가 저마다라 겉면을 칸으로 나눠 이어 붙인다.
//! 규칙의 상자가 딛고 부딪히는 자리이므로, 조각은 그 겉면에 붙이고 윗면은 평평하게 둔다.

use glam::{Quat, Vec3};
use sim::rpg::Element;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::models::{Rig, hex, instance, random};
use crate::fx::{self, Bulk, Style};
use crate::render::{CRYSTAL, ENERGY, GLOW, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::{self, *};

/// 넓은 면을 크기가 `cell`에 가까운 칸으로 나눈다. 칸의 가운데와, `cell`에 곱할 배율이다.
pub fn cells([wide, tall]: [f32; 2], cell: [f32; 2]) -> impl Iterator<Item = (Vec3, Vec3)> {
    let (across, up) = ((wide / cell[0]).round().max(1.0), (tall / cell[1]).round().max(1.0));
    let size = Vec3::new(wide / across / cell[0], tall / up / cell[1], 1.0);
    (0..(across * up) as u32).map(move |n| {
        let (c, r) = ((n % across as u32) as f32, (n / across as u32) as f32);
        (Vec3::new(((c + 0.5) / across - 0.5) * wide, ((r + 0.5) / up - 0.5) * tall, 0.0), size)
    })
}

/// 얇은 쪽이 앞(+z)을 보게 돌리는 회전과, 그때의 너비, 높이, 두께.
pub fn flat(half: Vec3) -> (Quat, [f32; 3]) {
    let size = half * 2.0;
    if size.y <= size.x.min(size.z) {
        (Quat::from_rotation_x(-FRAC_PI_2), [size.x, size.z, size.y])
    } else if size.x < size.z {
        (Quat::from_rotation_y(FRAC_PI_2), [size.z, size.y, size.x])
    } else {
        (Quat::IDENTITY, [size.x, size.y, size.z])
    }
}

/// 상자의 남, 북, 동, 서, 위, 아래 면. 면을 보는 회전, 가운데에서 면까지의 거리, 면의 너비와 높이다.
fn faces(half: Vec3) -> [(Quat, f32, [f32; 2]); 6] {
    let (y, x) = (Quat::from_rotation_y, Quat::from_rotation_x);
    let [w, h, d] = (half * 2.0).to_array();
    [(y(0.0), half.z, [w, h]), (y(PI), half.z, [w, h]), (y(FRAC_PI_2), half.x, [d, h]), (y(-FRAC_PI_2), half.x, [d, h]), (x(-FRAC_PI_2), half.y, [w, d]), (x(FRAC_PI_2), half.y, [w, d])]
}

/// 면 하나를 `shape`로 덮는다. `far`는 가운데에서 면까지의 거리다.
fn cover(rig: &mut Rig, shape: Shape, (turn, far, area): (Quat, f32, [f32; 2]), cell: [f32; 2], color: Vec3) {
    for (at, size) in cells(area, cell) {
        rig.turned(shape, turn * (at + Vec3::Z * far), turn, size, color);
    }
}

/// 얇은 띠는 긴 쪽을 따라 이어 붙인다.
fn strap(rig: &mut Rig, (turn, far, [wide, tall]): (Quat, f32, [f32; 2])) {
    let face = if tall > wide { (turn * Quat::from_rotation_z(FRAC_PI_2), far, [tall, wide]) } else { (turn, far, [wide, tall]) };
    cover(rig, GateStrap, face, [2.0 * face.2[1].max(0.4), face.2[1]], Vec3::ONE);
}

/// 두 점을 잇는 밧줄이나 사슬. 조각의 길이는 1이다.
pub fn cord(out: &mut Vec<Instance>, shape: Shape, from: Vec3, to: Vec3, thick: f32) {
    let way = to - from;
    let count = way.length().ceil().max(1.0);
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y));
    let size = Vec3::new(thick, way.length() / count, thick);
    out.extend((0..count as u32).map(|i| instance(shape, from + way * i as f32 / count, turn, size, Vec3::ONE.extend(1.0), PLAIN)));
}

/// 같은 번호의 스위치로 움직이는 문과 다리. 선 것은 색칠한 널에 쇠 창살을 댔고, 누운 것은 돌판에 짙은 칠보로 색을 두르고 쇠띠를 댔다.
pub fn gate(rig: &mut Rig, half: Vec3, color: Vec3) {
    let walls = faces(half);
    if half.y < 0.6 {
        // 다리는 화면을 채우므로 색은 알아보되 가라앉힌다.
        let color = color * 0.5;
        rig.material = STONE;
        rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, half * 2.0 - Vec3::new(0.02, 0.0, 0.02), hex(0x868e92));
        rig.material = PLAIN;
        for &(turn, far, area) in &walls[..4] {
            rig.lucent(Box, turn * Vec3::Z * (far - 0.03), turn, Vec3::new(area[0], area[1] - 0.04, 0.05), color * 0.6);
            strap(rig, (turn, far, area));
        }
        // 색은 딛는 면의 테두리와 가로띠, 두 끝의 메달에만 넣는다. 거의 튀어나오지 않는다.
        let along = half.z > half.x;
        let (long, wide) = if along { (half.z * 2.0, half.x * 2.0) } else { (half.x * 2.0, half.z * 2.0) };
        let turn = walls[4].0 * Quat::from_rotation_z(if along { 0.0 } else { FRAC_PI_2 });
        let top = |across: f32, far: f32| Vec3::Y * half.y + turn * Vec3::new(across, far, 0.0);
        for side in [-1.0, 1.0] {
            rig.lucent(Box, top(side * (wide / 2.0 - 0.17), 0.0), turn, Vec3::new(0.3, long - 0.04, 0.02), color * 0.7);
            let far = side * (long / 2.0 - 0.95);
            let size = (wide * 0.3).min(0.6);
            for (wide, high, light) in [(2.1, 0.03, 0.8), (1.5, 0.036, 0.25), (0.8, 0.042, 0.8)] {
                rig.lucent(Cylinder, top(0.0, far), Quat::IDENTITY, Vec3::new(size * wide, high, size * wide), color * light);
            }
            rig.turned(GemBezel, top(0.0, far), turn, Vec3::new(size, size, 0.25), Vec3::ONE);
        }
        let count = (long / 3.0).round().max(2.0);
        for i in 0..=count as u32 {
            let far = (i as f32 / count - 0.5) * (long - 0.4);
            rig.lucent(Box, top(0.0, far), turn, Vec3::new(wide - 0.04, 0.3, 0.02), color * 0.7);
            for (cell, size) in cells([wide, 0.3], [0.6, 0.3]) {
                rig.turned(GateStrap, top(cell.x, far), turn, (size * 0.3).with_z(1.0), Vec3::ONE);
            }
        }
        return;
    }
    // 통째로 칠하면 플라스틱 판으로 보인다. 그을린 널에 뾰족창만 색유리를 끼우고, 높은 문은 층마다 한 줄만 밝힌다.
    let tall = half.y > 3.0;
    let color = kindled(color) * if tall { 0.36 } else { 0.48 };
    rig.material = WOOD;
    rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, half * 2.0 - Vec3::splat(0.16), hex(0x4a3c32));
    rig.material = PLAIN;
    for (n, &(turn, far, area)) in walls[..5].iter().enumerate() {
        if area[0].min(area[1]) < 1.4 {
            // 옆이나 위에서 보아도 색이 읽히게 띠 밑까지 칠을 채운다.
            rig.lucent(Box, turn * Vec3::Z * (far - 0.05), turn, Vec3::new(area[0] - 0.06, area[1] - 0.06, 0.08), color * 0.4);
            strap(rig, (turn, far - 0.01, area));
            continue;
        }
        // 높은 문은 두 짝으로 갈라 창 하나가 한 짝을 채운다. 잔 창을 바둑판처럼 찍으면 무거워 보이지 않는다.
        let cell = if tall { (area[0] / 2.0).max(3.0) } else { 2.0 };
        // 비스듬히 보면 창살이 유리를 가리므로 문틀에도 같은 색을 가늘게 두른다.
        for side in [-1.0, 1.0] {
            rig.lucent(Box, turn * Vec3::new(side * (area[0] / 2.0 - 0.06), 0.0, far), turn, Vec3::new(0.06, area[1] - 0.04, 0.06), color * 0.5);
        }
        let rows = (area[1] / cell).round().max(1.0);
        for (at, size) in cells(area, [cell, cell]) {
            let light = if !tall || rows < 2.0 || ((at.y / area[1] + 0.5) * rows) as u32 % 3 == 1 { 1.0 } else { 0.35 };
            let size = size * Vec3::new(cell / 2.0, cell / 2.0, 1.0);
            rig.turned(GateScreen, turn * (at + Vec3::Z * (far - if n < 4 { 0.05 } else { 0.08 })), turn, size, Vec3::ONE);
            rig.lucent(GateEnamel, turn * (at + Vec3::Z * (far - 0.08)), turn, size, color * light);
        }
        if tall && n < 4 {
            // 두 짝이 맞물린 자리와 층마다 두꺼운 쇠띠를 댄다.
            let mut bar = |at: Vec3, lie: Quat, long: f32| {
                for (spot, size) in cells([long, 0.5], [1.0, 0.5]) {
                    rig.turned(GateStrap, turn * (at + lie * spot + Vec3::Z * (far + 0.06)), turn * lie, (size * 0.5).with_z(2.0), Vec3::ONE);
                }
            };
            bar(Vec3::ZERO, Quat::from_rotation_z(FRAC_PI_2), area[1]);
            (1..rows as u32).for_each(|row| bar(Vec3::Y * (row as f32 / rows - 0.5) * area[1], Quat::IDENTITY, area[0]));
            for row in (1..rows as u32).step_by(3) {
                let at = turn * Vec3::new(0.0, ((row as f32 + 0.5) / rows - 0.5) * area[1], far);
                let size = (area[0] * 0.3).min(0.8);
                rig.turned(GemBezel, at, turn, Vec3::splat(size), Vec3::ONE);
                rig.lucent(GemRound, at, turn, Vec3::new(size * 2.0, size * 2.0, 0.2), color);
            }
        }
    }
}

/// 오가는 발판. `time`이 있으면 밑에 태엽 장치가 돈다.
pub fn lift(rig: &mut Rig, half: Vec3, time: Option<f32>) {
    rig.material = WOOD;
    // 세로로 긴 것은 풍차의 날개다.
    let sail = half.y > half.x;
    rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, half * 2.0 - if sail { Vec3::ZERO } else { Vec3::new(0.08, 0.0, 0.08) }, hex(0x80664e));
    rig.material = PLAIN;
    if sail {
        faces(half)[2..4].iter().for_each(|&(turn, far, area)| cover(rig, GateScreen, (turn, far - 0.05, area), [2.0, 2.0], Vec3::ONE));
        return;
    }
    for (turn, far, [wide, _]) in &faces(half)[..4] {
        for (at, size) in cells([*wide, 1.0], [2.0, 1.0]) {
            rig.turned(LiftEdge, *turn * (at + Vec3::Z * *far), *turn, size.with_y(half.y / 0.35), Vec3::new(0.66, 0.68, 0.74));
        }
    }
    for i in 0..4 {
        let turn = Quat::from_rotation_y(i as f32 * FRAC_PI_2);
        let corner = turn * Vec3::new(1.0, 0.0, 1.0);
        rig.turned(LiftCorner, corner.signum() * half.with_y(0.0), turn, Vec3::new(1.0, half.y / 0.35, 1.0), Vec3::ONE);
    }
    if let Some(time) = time {
        let size = (half.x.min(half.z) / 1.7).min(1.6);
        rig.turned(LiftWorks, Vec3::NEG_Y * half.y, Quat::IDENTITY, Vec3::splat(size), Vec3::ONE);
        rig.turned(Gear, Vec3::NEG_Y * (half.y + 0.34 * size), Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(time * 1.5), Vec3::new(0.62, 0.62, 0.5) * size, hex(0xc08a30));
    }
}

/// 차고 오르는 판. 어느 층에서나 같은 볕에 바랜 석회석이고, 놋쇠 신발 자국이 찰 자리를 알려 준다.
pub fn rough(rig: &mut Rig, half: Vec3) {
    let (turn, [wide, tall, thick]) = flat(half);
    rig.rot *= turn;
    // 벽과 겉면이 같으므로 앞으로는 조금 내밀고 끝은 조금 줄여야 겹쳐 떨리지 않는다.
    let (wide, tall) = (wide - 0.06, tall - 0.06);
    rig.material = STONE;
    rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, Vec3::new(wide, tall, thick + 0.02), hex(0x8a7d68));
    rig.material = PLAIN;
    for face in [0.0, PI] {
        let turn = Quat::from_rotation_y(face);
        for (n, (at, size)) in cells([wide, tall], [2.0, 2.0]).enumerate() {
            // 맨 밑에는 이끼가 끼고, 나머지는 두 가지를 섞고 좌우를 뒤집어 줄이 맞아 보이지 않게 한다.
            let luck = random(n as u32 + (rig.at.x + rig.at.y * 7.0) as i32 as u32);
            let shape = if at.y - size.y < 0.1 - tall / 2.0 { FootholdMoss } else if luck < 0.5 { Foothold } else { FootholdPlain };
            let flip = if (luck * 8.0) as u32 % 2 == 0 { -1.0 } else { 1.0 };
            rig.turned(shape, turn * (at + Vec3::Z * thick / 2.0), turn, size * Vec3::new(flip, 1.0, 1.0), Vec3::splat(0.88 + 0.12 * (luck * 37.0).fract()));
        }
        // 잘린 판이 아니라 쌓은 벽으로 보이게 윗변에 갓돌을 얹는다.
        for (at, size) in cells([wide, 1.0], [2.0, 1.0]) {
            crate::crystal::piece(rig, Coping, turn * Vec3::new(at.x, tall / 2.0 + 0.11, thick / 2.0), turn, size.with_z(2.0), Vec3::splat(0.95));
        }
        // 발자국은 한 번에 오르는 높이마다 왼발과 오른발이 번갈아 찍혀 있다.
        let columns = (wide / 4.0).ceil();
        for column in 0..columns as u32 {
            for step in 0..(tall / 1.2) as u32 {
                let foot = if step % 2 == 0 { -0.24 } else { 0.24 };
                let at = Vec3::new((column as f32 + 0.5) / columns * wide - wide / 2.0 + foot, 0.7 + step as f32 * 1.2 - tall / 2.0, thick / 2.0 + 0.05);
                rig.lucent(Footmark, turn * at, turn, Vec3::new(-foot.signum(), 1.0, 1.0), Vec3::ONE);
            }
        }
    }
}

/// 얼음. `form`은 대시로 깨면 `FROZEN`, 아니면 `SOLID`다. 누운 것은 딛는 바닥이다. 무늬는 셰이더가 온 세상의 자리로 그려 이어 붙인 자국이 없다.
pub fn ice(rig: &mut Rig, half: Vec3, form: u32) {
    let (turn, [wide, tall, thick]) = flat(half);
    // 가장자리의 서리를 그리도록 크기의 절반을 색 자리에 넘긴다.
    let size = Vec3::new(wide, tall, thick);
    rig.out.push(Instance { form, ..instance(Box, rig.at, rig.rot * turn, size, (size / 2.0).extend(1.0), CRYSTAL) });
    if half.y >= 0.6 {
        for (n, (at, size)) in cells([wide, 1.0], [2.0, 1.0]).enumerate() {
            let flip = if random(n as u32 + 40) < 0.5 { -1.0 } else { 1.0 };
            rig.turned(IceCrest, turn * (at + Vec3::Y * tall / 2.0), turn, Vec3::new(size.x * flip, 1.0, thick), Vec3::ONE);
        }
    }
}

/// 물방울에 자란 연잎. `high`는 바닥에서 잎 가운데까지의 높이다.
pub fn sprout(rig: &mut Rig, half: Vec3, high: f32) {
    rig.turned(PadLeaf, Vec3::ZERO, Quat::IDENTITY, Vec3::new(half.x / 1.2, half.y / 0.35, half.z / 1.2), Vec3::ONE);
    let (foot, top) = (rig.at - Vec3::Y * high, rig.at - Vec3::Y * half.y * 0.8);
    if top.y > foot.y {
        cord(rig.out, VineStem, foot, top, 1.0);
    }
}

/// 어두운 홀에서도 묻히지 않게 짙은 빛깔을 띄운다. 짙고 옅은 차례는 그대로라 색약의 눈에도 갈린다.
pub fn kindled(color: Vec3) -> Vec3 {
    color * (0.8 / color.max_element().max(0.01)).max(1.0).sqrt()
}

/// 새긴 홈 속의 빛. `heat`가 1에 이르면 끓듯이 일렁이고, 그 밑에서는 잿불처럼 가라앉는다.
pub fn inlay(rig: &mut Rig, shape: Shape, at: Vec3, turn: Quat, size: Vec3, color: Vec3, heat: f32) {
    rig.material = if heat >= 1.0 { ENERGY } else { GLOW };
    rig.turned(shape, at, turn, size, kindled(color) * if heat >= 1.0 { 1.5 } else { heat });
    rig.material = PLAIN;
}

/// 켜진 것에서 떠오르는 불티
pub fn motes(out: &mut Vec<Instance>, at: Vec3, wide: f32, color: Vec3, time: f32, seed: u32, count: u32) {
    for n in 0..count {
        let luck = |k: u32| random(seed.wrapping_mul(7).wrapping_add(n * 5 + k));
        let p = (time * (0.35 + 0.25 * luck(0)) + luck(1)).fract();
        let spot = at + Quat::from_rotation_y(luck(2) * TAU + p * 2.0) * Vec3::X * wide * (0.3 + 0.7 * luck(3)) + Vec3::Y * p * 1.8;
        fx::sprite(out, spot, 0.22 + 0.2 * luck(4), (color.lerp(Vec3::new(1.0, 0.5, 0.16), 0.4), (p * PI).sin()), (1, luck(4), 0.0));
    }
}

/// 갈라진 돌판의 발판. `down`은 꺼진 정도(0~1)다. 틈으로 비치는 밑의 빛이 짙어진다.
pub fn plate(rig: &mut Rig, down: f32, color: Vec3, time: f32) {
    let lift = Vec3::Y * (0.13 - 0.10 * down);
    rig.lucent(PlateStone, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::splat(0.75));
    rig.lucent(PlateTracery, lift, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    // 비어 있는 판도 밟을 곳으로 보이게 느리게 숨 쉬며 둘레의 바닥을 물들인다.
    let breath = 0.5 + 0.5 * (time * 1.8 + rig.at.x).sin();
    let glow = kindled(color);
    inlay(rig, PlateGem, lift, Quat::IDENTITY, Vec3::ONE, color, if down > 0.5 { 1.0 } else { 0.80 + 0.19 * breath });
    let at = rig.at;
    fx::floor(rig.out, at + Vec3::Y * 0.26, 4.6, (glow, 0.26 + 0.12 * breath + 0.12 * down), (3, 0.0));
    fx::sprite(rig.out, at + Vec3::Y * 0.35, 3.0, (glow, 0.22 + 0.12 * breath + 0.2 * down), (0, 0.0, 0.0));
    let seed = at.x as i32 as u32;
    motes(rig.out, at + Vec3::Y * 0.2, 1.1, glow, time, seed, if down > 0.5 { 7 } else { 2 });
}

/// 갈고리를 걸 고리의 처지
pub enum Hold {
    /// 스위치를 켜야 한다. 스위치의 색이다.
    Shut(Vec3),
    Ready,
    /// 지금 누르면 걸린다.
    Aimed,
}

/// 불집을 매단 무쇠 고리. 걸 수 있으면 불씨가 살아 있고, 겨누면 쇠가 달아오르며 불길이 선다.
pub fn hook(rig: &mut Rig, hold: Hold, time: f32) {
    let ember = hex(0xe07a28);
    let (size, color, heat, halo) = match hold {
        Hold::Shut(color) => (1.3, color, 0.45, 0.16),
        Hold::Ready => (1.8, ember, 0.85 + 0.12 * (time * 2.4 + rig.at.x).sin(), 0.30),
        Hold::Aimed => (2.1, hex(0xffa838), 1.0, 0.85),
    };
    rig.lucent(HookRing, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), if heat < 0.5 { Vec3::splat(0.6) } else { Vec3::ONE });
    inlay(rig, HookGlow, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), color, heat);
    let (at, heart) = (rig.at, rig.at + Vec3::Y * 0.08 * size);
    fx::sprite(rig.out, at, size * 1.7, (color, halo), (0, 0.0, 0.0));
    if heat >= 0.5 {
        fx::flame(rig.out, heart - Vec3::Y * 0.08, size * if heat >= 1.0 { 0.62 } else { 0.30 }, 0.9, at.x as i32 as u32);
    }
    if heat >= 1.0 {
        fx::ringed(rig.out, at, 3.7 + 0.15 * (time * 6.0).sin(), color);
        motes(rig.out, at, 1.0, color, time, at.x as i32 as u32, 7);
    }
}

/// 문의 양쪽에 박은 원소의 문장. 홈마다 그 원소가 살아 있다. 문장의 자리와 반지름을 돌려준다.
fn sigils(rig: &mut Rig, (stone, glow): (Shape, Shape), [wide, tall, far]: [f32; 3], color: Vec3) -> ([Vec3; 2], f32) {
    let size = (wide.min(tall) * 0.36).min(1.5);
    let spots = [0.0, PI].map(|face| {
        let side = Quat::from_rotation_y(face);
        let at = side * Vec3::Z * far;
        rig.lucent(stone, at, side, Vec3::splat(size / 1.1), Vec3::ONE);
        inlay(rig, glow, at, side, Vec3::splat(size / 1.1), color, 1.0);
        rig.at + rig.rot * (at + side * Vec3::Z * 0.25)
    });
    (spots, size)
}

/// 바람이나 불로 여는 봉인. 얇은 쪽이 앞이다. 앞에서 본 너비로 그리고 옆을 보는 벽이면 돌린다.
pub fn seal(rig: &mut Rig, element: Element, half: Vec3, time: f32) {
    let size = half * 2.0;
    let side = size.x < size.z;
    let (wide, thick) = if side { (size.z, size.x) } else { (size.x, size.z) };
    rig.rot = Quat::from_rotation_y(if side { FRAC_PI_2 } else { 0.0 });
    let size = [wide, size.y, thick];
    if element == Element::Wind { storm(rig, size, time) } else { furnace(rig, size, time) }
}

/// 불로 녹이는 쇠문. 문장의 홈에서 쇳물이 끓고 틈으로 불티와 그을음이 샌다.
fn furnace(rig: &mut Rig, [wide, tall, thick]: [f32; 3], time: f32) {
    let hot = hex(0xff5a18);
    gate(rig, Vec3::new(wide, tall, thick) / 2.0, hex(0x30201c));
    let (spots, size) = sigils(rig, (SigilFire, SigilFireGlow), [wide, tall, thick / 2.0 + 0.04], hot * (0.85 + 0.15 * (time * 3.0).sin()));
    for (n, at) in spots.into_iter().enumerate() {
        let seed = n as u32 * 40;
        fx::sprite(rig.out, at, size * 3.4, (hot, 0.5), (0, 0.0, 0.0));
        fx::flame(rig.out, at - Vec3::Y * size * 0.62, size * 1.25, 0.32, seed);
        motes(rig.out, at, size, hot, time, seed + 9, 7);
        let p = (time * 0.3 + n as f32 * 0.4).fract();
        fx::puff(rig.out, at + Vec3::Y * (size * 0.5 + p * 1.1), 1.3, hex(fx::SOOT), (seed, p));
    }
}

/// 물을 기다리는 검은 연꽃. 이슬이 꽃잎 끝에 맺혀 그릇으로 떨어진다.
pub fn lotus(rig: &mut Rig, time: f32) {
    rig.lucent(SeedBowl, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.15), Vec3::ONE);
    let (at, blue) = (rig.at, hex(0x4a9ad0));
    fx::sprite(rig.out, at + Vec3::Y * 0.2, 2.6, (blue, 0.34 + 0.08 * (time * 2.0).sin()), (0, 0.0, 0.0));
    fx::sigil(rig.out, at, 1.9, Element::Water, 0.7);
    // 맺혀 부풀다가 떨어지는 큰 물방울
    let p = (time * 0.45 + at.x).fract();
    let (grown, fall) = ((p / 0.6).min(1.0), ((p - 0.6) / 0.25).clamp(0.0, 1.0));
    if fall < 1.0 {
        fx::missile(rig.out, Style::Of(Element::Water), at + Vec3::Y * (1.25 - 0.65 * fall * fall), Vec3::NEG_Y, 0.04 + 0.08 * grown, (0, 0.0));
    } else {
        fx::splash(rig.out, at + Vec3::Y * 0.5, 0.9, (at.x as i32 as u32, (p - 0.85) / 0.15));
    }
    for n in 0..5u32 {
        let p = (time * 0.6 + random(n + 3)).fract();
        let side = Quat::from_rotation_y(n as f32 * TAU / 5.0) * Vec3::X;
        fx::sprite(rig.out, at + side * (0.34 + 0.10 * p) + Vec3::Y * (0.12 - 0.5 * p * p), 0.12, (Vec3::ONE, (1.0 - p) * 3.0), (5, random(n), 0.0));
    }
}

/// 바람으로 걷어 내는 먹구름. 쇠살 사이에 갇혀 뒤척이고, 가운데의 문장에서 바람이 말려 나온다.
fn storm(rig: &mut Rig, [wide, tall, thick]: [f32; 3], time: f32) {
    rig.material = STONE;
    rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, Vec3::new(wide, tall, thick * 0.5), hex(0x3a3e44));
    rig.material = PLAIN;
    for (side, face) in [-1.0, 1.0].into_iter().enumerate() {
        for (n, (at, size)) in cells([wide - 0.8, tall - 0.4], [1.9, 1.3]).enumerate() {
            // 줄이 맞으면 벽돌처럼 보이므로 자리와 기울기와 크기를 흩뜨린다.
            let luck = |salt| random((n + side * 60) as u32 + salt) - 0.5;
            let turn = Quat::from_rotation_y(luck(0) * 0.8) * Quat::from_rotation_z(luck(20) * 0.9 + (time * 0.5 + luck(7) * 9.0).sin() * 0.06);
            let at = at + Vec3::new(luck(150) * 0.5, luck(170) * 0.45, face * (thick * 0.3 + luck(190) * 0.15));
            rig.turned(Thunderhead, at, turn, size * Vec3::new(1.5, 1.3, 0.6) * (1.0 + luck(230) * 0.4), hex([0x565e6c, 0x626a7a, 0x4c5462][n % 3]));
        }
    }
    // 가끔 속에서 번개가 비친다.
    let spark = (time * 1.3 + rig.at.x).sin().max(0.0).powi(9) * 0.5;
    let count = (wide / 2.4).round().max(1.0);
    for n in 0..count as u32 {
        let x = ((n as f32 + 0.5) / count - 0.5) * wide;
        fx::bulk(rig.out, (Bulk::Cloud, Style::Tint(hex(0x2c3444))), rig.at + rig.rot * Vec3::X * x, rig.rot, Vec3::new(wide / count * 1.5, tall * 1.12, thick + 1.7), 0.9, (n * 70 + 20, spark));
    }
    let wind = hex(0x76ccba);
    let (spots, size) = sigils(rig, (SigilWind, SigilWindGlow), [wide, tall, thick / 2.0 + 0.62], wind * 0.8);
    for (n, at) in spots.into_iter().enumerate() {
        let face = rig.rot * Quat::from_rotation_y(n as f32 * PI);
        fx::sprite(rig.out, at, size * 3.0, (wind, 0.35), (0, 0.0, 0.0));
        fx::swirl(rig.out, at + face * Vec3::Z * 0.1, face * Quat::from_rotation_x(FRAC_PI_2), size * 1.25, 0.8, 0.8);
        for k in 0..5u32 {
            // 바깥에서 가운데로 말려 드는 바람과 마른 잎
            let p = (time * 0.4 + k as f32 / 5.0).fract();
            let spin = face * Quat::from_rotation_z(k as f32 * 2.4 - p * 4.0);
            let spot = at + spin * Vec3::X * size * (1.7 - 1.4 * p) + face * Vec3::Z * 0.2;
            fx::trail(rig.out, spot, spin * Vec3::new(-0.35, -1.0, 0.0), (0.09, 1.1), (wind, (p * PI).sin() * 0.6), k * 31);
            rig.out.push(instance(WindLeaf, spot, spin * Quat::from_rotation_x(time * 4.0 + k as f32), Vec3::splat(0.26 * (p * PI).sin()), hex(0x57503a).extend(1.0), PLAIN));
        }
    }
}
