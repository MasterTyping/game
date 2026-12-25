//! 째깍의 무대. 시계탑의 꼭대기에 누운 커다란 시계판과 서로 반대로 도는 두 고리, 종 기둥, 다리가 되는 바늘.

use glam::{Quat, Vec3};
use sim::World;
use sim::arena::Piece;
use sim::castle::Place;
use sim::clock::face::{BRIDGE, GROOVE, HUB, INNER, LAP, PILLAR, PORCH, RIM};
use sim::garden::hill::spot;
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::IRON;
use crate::fx;
use crate::dressing::gothic;
use crate::models::{Rig, hex, random};
use crate::render::{BRICK, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

/// 달빛이 센 무대에서 테가 예고보다 눈에 띄지 않게 묵은 놋쇠와 구리로 둔다.
const BRASS: u32 = 0x8a6c34;
const COPPER: u32 = 0x5e5450;
/// 푸른 달빛 아래에서 잿빛으로 보이도록 따뜻한 쪽으로 기울인 판석의 빛.
const FACE: u32 = 0x736c62;

/// 물결이 나올 쪽을 알리는 테의 반지름.
pub const EDGE: f32 = RIM - 0.6;
const WALL: u32 = 0x82868c;
const TRIM: u32 = 0xaeb0b4;
/// 가운데 판의 푸른 칠과 별.
const ENAMEL: u32 = 0x2b343a;
const STAR: u32 = 0xb89a5c;
/// 안쪽 고리의 두 돌빛.
const INLAY: [u32; 2] = [0x665f56, 0x5b554d];
/// 판석 사이의 줄눈.
const JOINT: u32 = 0x24221f;

const WALL_DIAL: f32 = 19.0;

/// 벽에 건 시계판의 자리와 돌아선 각도. 서쪽은 들어설 때의 화면을 가로막아 비운다.
fn walls() -> impl Iterator<Item = (Vec3, Quat)> {
    [0, 2, 3].into_iter().map(|n| Quat::from_rotation_y(n as f32 * FRAC_PI_2)).map(|turn| (turn * Vec3::new(0.0, 14.4, -44.8), turn))
}

/// 움직이지 않는 것: 가운데 판, 양쪽 난간, 판을 받친 탑과 놋쇠 테.
pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let Some(center) = level.floor.as_ref().and_then(|f| f.stage.center) else { return };
    let mut rig = Rig::new(out, center, Quat::IDENTITY);
    let wide = HUB * 2.02;
    rig.part(Cylinder, [0.0, -0.3, 0.0], [wide, 0.6, wide], ENAMEL);
    // 겹친 원판으로 띠를 만든다. 둥근 고리는 판과 같은 높이에서 얼룩진다. 멀리서도 겹치지 않게 4 cm씩 띄운다.
    rig.part(Cylinder, [0.0, -0.06, 0.0], [wide * 0.9, 0.2, wide * 0.9], BRASS);
    rig.part(Cylinder, [0.0, -0.02, 0.0], [wide * 0.76, 0.2, wide * 0.76], ENAMEL);
    rig.part(Cylinder, [0.0, 0.1, 0.0], [3.4, 0.1, 3.4], BRASS);
    for n in 0..12 {
        let turn = Quat::from_rotation_y(n as f32 * TAU / 12.0);
        let long = if n % 3 == 0 { 3.6 } else { 2.0 };
        rig.turned(Box, turn * Vec3::X * (2.0 + long / 2.0) + Vec3::Y * 0.1, turn, Vec3::new(long, 0.05, if n % 3 == 0 { 0.5 } else { 0.22 }), hex(STAR));
    }
    // 판을 받친 탑. 홈과 떨어진 자리로 내려다보인다.
    rig.material = STONE;
    rig.part(Cylinder, [0.0, -24.6, 0.0], [wide * 0.8, 45.0, wide * 0.8], WALL);
    rig.material = STONE;
    for y in [-2.2, -9.0, -18.0] {
        rig.part(Cylinder, [0.0, y, 0.0], [wide * 0.9, 1.0, wide * 0.9], TRIM);
    }
    for n in 0..6 {
        let turn = Quat::from_rotation_y(n as f32 * TAU / 6.0);
        gothic::window(rig.out, center + turn * Vec3::Z * (wide * 0.4 - 0.05) - Vec3::Y * 13.5, turn, [1.4, 4.0], TRIM, Some(hex(0x5a6f9c)));
    }
    // 판을 두른 멈춘 테. 고리가 돌아도 시각은 이 눈금으로 읽는다.
    let mut rig = Rig::new(out, center, Quat::IDENTITY);
    let door = |turn: f32| turn.sin().abs() < 0.2;
    for n in 0..60 {
        let turn = n as f32 * TAU / 60.0;
        if door(turn) {
            continue;
        }
        let rot = Quat::from_rotation_y(turn);
        let hour = n % 5 == 0;
        rig.material = STONE;
        rig.turned(Box, spot(turn, RIM + 1.5) - Vec3::Y * 0.4, rot, Vec3::new(1.5, 0.9, 3.4), hex(INLAY[n % 2]));
        rig.material = PLAIN;
        rig.turned(Box, spot(turn, RIM + 1.5) + Vec3::Y * 0.1, rot, Vec3::new(1.3, 0.2, if hour { 0.6 } else { 0.18 }), hex(TRIM) * 0.5);
        if hour {
            // 시각마다 양옆에 선 촛대. 센 달빛 속에서도 판의 끝에 따뜻한 빛이 고인다.
            for side in [-0.05, 0.05] {
                let (foot, size) = (spot(turn + side, RIM + 1.5), Vec3::splat(1.1));
                rig.turned(IronCandelabrum, foot, rot, size, Vec3::ONE);
                gothic::flames(rig.out, CandelabrumFlames, center + foot, rot, size, hex(gothic::style(Place::Clock).lamp));
            }
        }
    }
    // 벽의 세 쪽에 뒤에서 달빛이 비치는 시계판을 건다.
    let mut rig = Rig::new(out, center, Quat::IDENTITY);
    for (at, turn) in walls() {
        super::dial(&mut rig, at, WALL_DIAL, turn);
    }
    // 시계판이 없는 벽에는 바닥 가까이에서 시작하는 큰 창을 내어, 째깍과 이야기하는 화면의 뒤를 채운다.
    let style = gothic::style(Place::Clock);
    for n in (0..16).filter(|n| ![0, 8, 12].contains(n)) {
        let turn = Quat::from_rotation_y(n as f32 * TAU / 16.0);
        crate::hall::window(rig.out, center + turn * Vec3::new(0.0, 1.0, -45.6), turn, Vec3::new(2.3, 2.5, 1.0), hex(style.stone), hex(style.panes[n % 2]));
    }
    let [far, deep] = PORCH;
    for side in [-1.0, 1.0] {
        let mut rig = Rig { material: STONE, ..Rig::new(out, center + Vec3::X * side * (RIM + GROOVE / 2.0 + far / 2.0), Quat::IDENTITY) };
        for n in 0..24 {
            let at = [((n % 4) as f32 - 1.5) * far / 4.0, -0.3, ((n / 4) as f32 - 2.5) * deep / 3.0];
            rig.part(Box, at, [far / 4.0 - 0.06, 0.6, deep / 3.0 - 0.06], INLAY[(n / 4 + n) % 2]);
        }
        rig.material = STONE;
        rig.part(Box, [0.0, -1.3, 0.0], [far * 0.96, 1.4, deep * 1.94], TRIM);
        rig.material = STONE;
        rig.part(Box, [side * 0.8, -20.0, 0.0], [far * 0.6, 36.0, deep * 1.4], WALL);
        rig.material = PLAIN;
        for z in [-deep, deep] {
            rig.part(Box, [0.0, 0.9, z], [far, 0.16, 0.2], BRASS);
            for n in 0..5 {
                rig.part(Cylinder, [(n as f32 - 2.0) * far / 4.4, 0.45, z], [0.16, 0.9, 0.16], IRON);
            }
        }
    }
}

/// 틱마다 움직이는 것: 두 고리, 종 기둥, 다리가 되는 바늘, 밑에서 도는 톱니.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some((center, floor)) = world.level.floor.as_ref().and_then(|f| Some((f.stage.center?, f))) else { return };
    let room = floor.room(center);
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == room) {
        return;
    }
    let mut rig = Rig::new(out, center, Quat::IDENTITY);
    for (n, (far, wide, y, metal)) in [(13.0, 13.0, -6.0, 1), (24.5, 12.0, -8.0, 0), (13.0, 11.0, -11.0, 2), (24.5, 14.0, -6.5, 1), (12.0, 14.0, -8.5, 0), (24.5, 12.0, -10.0, 2)].into_iter().enumerate() {
        let spin = Quat::from_rotation_y(time * if n % 2 == 0 { 3.0 } else { -3.0 } / wide);
        super::gear(&mut rig, spot(n as f32 * TAU / 6.0 + 0.4, far) + Vec3::Y * y, spin * Quat::from_rotation_x(-FRAC_PI_2), wide, metal);
    }
    // 판과 벽 사이의 어둠에서 맞물려 도는 톱니
    for n in 0..8 {
        let spin = Quat::from_rotation_y(time * if n % 2 == 0 { 0.3 } else { -0.3 });
        super::gear(&mut rig, spot((n as f32 + 0.5) * TAU / 8.0, 39.3) - Vec3::Y * (7.0 + (n % 2) as f32 * 2.0), spin * Quat::from_rotation_x(-FRAC_PI_2), 10.5, n % 3);
    }
    for (at, turn) in walls() {
        super::hand(&mut rig, DialHour, at - turn * Vec3::Z * 0.04, turn, time * 0.02 + 1.0, WALL_DIAL * 0.30);
        super::hand(&mut rig, DialMinute, at + turn * Vec3::Z * 0.08, turn, time * 0.24, WALL_DIAL * 0.44);
    }
    let shake = |p: &Piece, n: usize| if p.shakes() { Vec3::new((time * 71.0 + n as f32).sin(), (time * 93.0).sin(), (time * 83.0).cos()) * 0.07 } else { Vec3::ZERO };
    for (n, piece) in floor.stage.pieces.iter().enumerate().filter(|(_, p)| p.part < 1.0) {
        for (k, mut b) in piece.boxes(&world.level).enumerate() {
            if piece.post.is_none() && piece.phases.start == 0 {
                // 안으로 뻗어 둔 몫은 밟히기만 하고, 보이기로는 홈을 남긴다.
                let cut = (if n == 0 { HUB } else { INNER }) * (1.0 - LAP) + GROOVE;
                b.half.x -= cut / 2.0;
                b.center += b.rot * Vec3::X * cut / 2.0;
            }
            let mut rig = Rig::new(out, b.center + Vec3::Y * b.half.y + shake(piece, n), b.rot * Quat::from_rotation_z(piece.part * 0.4));
            // 이웃한 상자의 윗면이 겹쳐도 번쩍이지 않게 조금 엇갈린다.
            let lift = (k % 2) as f32 * 0.012;
            match () {
                _ if piece.post.is_some() => pillar(&mut rig, time),
                _ if n == 0 => inner(&mut rig, b.half, k, lift),
                _ if piece.phases.start > 0 => hand(&mut rig, b.half),
                _ => outer(&mut rig, b.half, k, lift),
            }
            if piece.shakes() {
                // 떨어질 시각은 붉은 금으로 미리 알린다.
                fx::doom(rig.out, rig.at, rig.rot, b.half, (b.center - center).with_y(0.0).length());
            }
        }
    }
}

/// 고리의 한 칸에 까는 부채꼴 줄의 판석. 긴 널로 보이지 않게 한 장씩 놓는다. `middle`은 칸의 가운데의 반지름이다.
fn flags(rig: &mut Rig, middle: f32, half: f32, [rows, columns]: [u32; 2], color: u32, lift: f32) {
    let (long, slope) = (half * 2.0 / rows as f32, (PI / 16.0).tan());
    rig.material = BRICK;
    for n in 0..rows * columns {
        let x = (n / columns) as f32 * long - half + long / 2.0;
        // 줄의 바깥 끝까지 채우고, 이웃한 칸과 겹치는 몫은 높이를 엇갈려 가린다.
        let wide = (middle + x + long / 2.0) * slope * 2.0 / columns as f32;
        let z = ((n % columns) as f32 + 0.5 - columns as f32 / 2.0) * wide;
        rig.turned(Box, Vec3::new(x, lift - 0.14, z), Quat::IDENTITY, Vec3::new(long - 0.08, 0.3, wide - 0.08), hex(color) * (0.86 + random(n * 7 + color % 97) * 0.28));
    }
    rig.material = STONE;
    // 이웃한 칸과 만나는 줄눈
    let turn = Quat::from_rotation_y(PI / 16.0);
    rig.turned(Box, Vec3::NEG_X * middle + turn * Vec3::X * middle / (PI / 16.0).cos() + Vec3::Y * 0.02, turn, Vec3::new(half * 2.0, 0.03, 0.09), hex(JOINT));
}

/// 안쪽 고리의 한 칸. 솟으면 놋쇠 이를 두른 옆면이 드러난다.
fn inner(rig: &mut Rig, half: Vec3, k: usize, lift: f32) {
    rig.material = STONE;
    rig.part(Box, [0.0, lift - 0.21, 0.0], [half.x * 2.0, 0.3, half.z * 2.0], JOINT);
    flags(rig, (INNER + HUB) / 2.0, half.x, [3, 2], INLAY[k % 2], lift);
    rig.material = PLAIN;
    for side in [-1.0, 1.0] {
        // 안쪽 모서리는 이웃과 겹치므로 제 폭만큼만 두른다.
        let wide = (INNER + HUB) / 2.0 + side * half.x;
        let wide = wide * (PI / 16.0).tan() * 2.0;
        rig.part(Box, [side * (half.x - 0.2), lift + 0.02, 0.0], [0.4, 0.08, wide], BRASS);
        rig.part(Box, [side * (half.x - 0.12), -1.0, 0.0], [0.2, 1.7, wide], COPPER);
        for i in 0..3 {
            rig.part(Box, [side * half.x, -1.1, (i as f32 - 1.0) * wide / 3.0], [0.24, 1.1, wide / 7.0], IRON);
        }
    }
    rig.part(Box, [0.6, lift + 0.02, 0.0], [half.x * 0.9, 0.05, 0.16], BRASS);
}

/// 바깥 고리의 한 칸. 잿빛 돌판에 시각의 막대와 분의 눈금이 있다.
fn outer(rig: &mut Rig, half: Vec3, k: usize, lift: f32) {
    rig.material = STONE;
    rig.part(Box, [0.0, lift - 0.31, 0.0], [half.x * 2.0, 0.5, half.z * 2.0], JOINT);
    flags(rig, RIM - half.x, half.x, [4, 3], FACE, lift);
    rig.part(Box, [0.0, -1.0, 0.0], [half.x * 1.94, 1.1, half.z * 1.7], INLAY[1]);
    rig.material = PLAIN;
    let near = (INNER + GROOVE) * (PI / 16.0).tan() * 2.0;
    rig.part(Box, [half.x - 0.35, lift + 0.02, 0.0], [0.7, 0.08, half.z * 2.0], BRASS);
    rig.part(Box, [0.2 - half.x, lift + 0.02, 0.0], [0.4, 0.08, near], BRASS);
    for i in 0..4 {
        let z = (i as f32 - 1.5) * half.z / 2.0;
        rig.part(Box, [half.x - 1.3, lift + 0.02, z], [1.0, 0.05, 0.14], INLAY[1]);
    }
    rig.part(Box, [0.4, lift + 0.02, 0.0], [half.x * 0.9, 0.06, if k == 0 { 0.8 } else { 0.35 }], TRIM);
}

/// 들이받으면 울리며 박히는 종 기둥. 원점은 윗면이다.
fn pillar(rig: &mut Rig, time: f32) {
    let [_, wide, high] = PILLAR;
    let wide = wide * 2.0;
    rig.part(Cylinder, [0.0, 0.3 - high, 0.0], [wide * 1.35, 0.6, wide * 1.35], IRON);
    rig.material = STONE;
    rig.part(Cylinder, [0.0, -high / 2.0, 0.0], [wide * 0.8, high, wide * 0.8], TRIM);
    rig.material = PLAIN;
    for (y, grow) in [(1.3, 1.02), (2.5, 0.95), (3.7, 1.02)] {
        rig.part(Cylinder, [0.0, y - high, 0.0], [wide * grow, 0.34, wide * grow], BRASS);
    }
    // 머리의 종. 밑이 벌어지고 추가 흔들린다.
    rig.part(Cylinder, [0.0, 0.15, 0.0], [wide * 1.3, 0.4, wide * 1.3], BRASS);
    rig.part(Cylinder, [0.0, 0.75, 0.0], [wide * 0.95, 1.0, wide * 0.95], 0xc89a44);
    rig.part(Ball, [0.0, 1.25, 0.0], [wide * 0.95, 1.0, wide * 0.95], 0xc89a44);
    rig.turned(Gear, Vec3::Y * 1.95, Quat::from_rotation_y(time) * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(0.7, 0.7, 0.5), hex(COPPER));
}

/// 다리가 되는 시곗바늘. 가운데의 축부터 끝까지 이어 보인다.
fn hand(rig: &mut Rig, half: Vec3) {
    let [from, to, wide, _] = BRIDGE;
    let middle = (from + to) / 2.0;
    rig.part(Box, [0.0, -0.2, 0.0], [half.x * 2.0, 0.4, wide * 2.0], 0x2c3f63);
    for side in [-1.0, 1.0] {
        rig.part(Box, [0.0, -0.1, side * (wide - 0.12)], [half.x * 2.0, 0.26, 0.24], BRASS);
    }
    // 판 위에서는 바닥에 붙은 얇은 살이다.
    rig.part(Box, [-middle + from / 2.0, -0.09, 0.0], [from, 0.06, 0.7], 0x2c3f63);
    rig.turned(Cylinder, Vec3::new(half.x - 2.2, 0.02, 0.0), Quat::IDENTITY, Vec3::new(2.4, 0.05, 2.4), hex(BRASS));
}
