//! 무너진 신자석: 골짜기의 물레바퀴와 수로, 부러진 기둥, 벼랑의 바위, 길가의 촛대.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};
use sim::World;
use sim::castle::Place;
use sim::garden::meadow::{CROWN, CROWNS, HILLS, POOL, WATER};
use sim::garden::wheel::{self, MIDDLE, REACH, VALLEY};
use sim::level::{Level, Look};

use super::{THEME, turf};
use crate::dressing::gothic;
use crate::models::{Rig, hex, instance, random};
use crate::render::{BRICK, GLAZED, GLOW, Instance, PLAIN, STONE, WOOD};
use crate::shapes::Shape::*;

const WIDE: f32 = 345.0;

pub fn decor(out: &mut Vec<Instance>, level: &Level, at: f32) {
    let at = at + wheel::WIDE;
    north(out, at);
    valley(out, at);
    aqueduct(out, at);
    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    stands(rig.out, at, &STANDS);
    // 길의 끝에 처음부터 보이는 큰 장미창. 바람을 타고 넘는 높은 벽에, 앞에 걸린 안내판을 비켜 났다.
    rose(rig.out, Vec3::new(at + 287.98, 23.4, -7.2), 1.8);
    // 오르는 단의 민 앞면에 두른 막힌 홍예
    for (x, y, tall) in [(100.0, 0.0, 5.0), (206.0, 5.2, 5.0), (256.4, 13.4, 5.6), (298.0, 15.6, 5.0)] {
        for z in [-7.85, 0.45] {
            arcade(rig.out, Vec3::new(at + x, y, z), -FRAC_PI_2, 8.3, tall);
        }
    }
    // 무너진 천장 조각의 발치에 흩어진 돌과 부러진 기둥
    for (x, y, z, size) in [(50.8, 0.0, -20.0, 1.0), (51.0, 0.0, -28.0, 1.1), (68.8, 0.0, -31.0, 1.2), (85.0, 0.0, -17.0, 1.0), (84.8, 0.0, -25.4, 1.2), (99.0, 0.0, -13.4, 1.1), (133.0, 5.2, -10.8, 0.8)] {
        rubble(rig.out, Vec3::new(at + x, y, z), size);
        if y == 0.0 {
            column(rig.out, Vec3::new(at + x, y, z - 1.4), x, size * 1.4);
        }
    }
    // 물받이 옆벽 위의 초 무더기. 바닥이 없는 골짜기에서도 불빛이 이어진다.
    for x in [-10.0, -5.0, 0.0, 5.0, 10.0] {
        for side in [-1.0, 1.0] {
            candles(rig.out, POOL + Vec3::new(at + x, -0.08, side * (WATER.y / 2.0 + 0.45)), x);
        }
    }
    // 성가대석의 높은 벽을 채운 큰 창. 신자석에 들어설 때부터 길의 끝에서 빛난다.
    let west = Quat::from_rotation_y(-FRAC_PI_2);
    for (z, size) in [(-8.6, 1.1), (-0.35, 1.3), (7.9, 1.1)] {
        let (foot, size) = (Vec3::new(218.5, 38.6, z), Vec3::new(1.75, size, 1.0));
        rig.material = BRICK;
        rig.turned(HallWindow, foot, west, size, hex(THEME.trim));
        rig.out.push(Instance { form: GLAZED, ..instance(HallGlass, foot + Vec3::X * at, west, size, (hex(gothic::style(Place::Garden).panes[0]) * 2.4).extend(1.0), GLOW) });
    }
    // 내리막의 남쪽 쇠울타리. 꺾인 바닥을 따라간다.
    for b in level.blocks.iter().filter(|b| matches!(b.look, Look::Floor | Look::Slope) && b.center.z > 5.0 && (at..at + WIDE).contains(&b.center.x)) {
        let mut rig = Rig::new(rig.out, b.center, b.rot);
        let bays = (b.half.z / 0.75).round();
        // 블록의 +x 끝이 남쪽인지 북쪽인지는 돌아간 쪽에 달렸다.
        let south = (b.rot * Vec3::X).z.signum() * (b.half.x - 0.15);
        for i in 0..bays as u32 {
            let along = (i as f32 * 2.0 + 1.0 - bays) * b.half.z / bays;
            rig.turned(Spears, Vec3::new(south, b.half.y, along), Quat::from_rotation_y(FRAC_PI_2), Vec3::new(b.half.z / bays / 0.75, 1.0, 1.0), Vec3::ONE);
        }
    }
    // 벼랑: 윗면의 풀과 앞면의 바위
    let top = level.blocks.iter().find(|b| b.look == Look::Prop && (b.center - Vec3::new(at + 30.0, 11.9, -9.0)).length() < 1.0);
    if let Some(b) = top {
        turf(&mut rig, b.center + Vec3::Y * b.half.y - Vec3::X * at, b.half.x, b.half.z);
    }
    rig.material = STONE;
    for i in 0..34 {
        let x = 24.0 + random(i + 1500) * 12.0;
        let y = 0.6 + random(i + 1600) * 10.0;
        // 구멍의 입구는 비워 둔다.
        if (27.6..32.4).contains(&x) && y < 4.0 {
            continue;
        }
        let size = 1.0 + random(i + 1700) * 1.2;
        rig.turned(Crag, Vec3::new(x, y, -6.1), Quat::from_rotation_z(i as f32), Vec3::new(size * 1.5, size * 1.2, 0.8), Vec3::ONE);
    }
}

/// 북쪽의 무너진 천장 조각들과, 가시 위로 남은 부러진 기둥들.
fn north(out: &mut Vec<Instance>, at: f32) {
    let mut rig = Rig::new(out, Vec3::X * at, Quat::IDENTITY);
    for [west, east, north, south, top] in HILLS {
        turf(&mut rig, Vec3::new((west + east) / 2.0, top, (north + south) / 2.0), (east - west) / 2.0, (south - north) / 2.0);
    }
    for [x, y, z] in CROWNS {
        turf(&mut rig, Vec3::new(x, y, z), CROWN / 2.0, CROWN / 2.0);
        rig.material = BRICK;
        let (foot, top) = (-24.0, y - 0.2);
        let count = ((top - foot) / 9.0_f32).ceil();
        let tall = (top - foot) / count;
        // 껍데기의 기둥은 앞에서만 보이므로 넷을 등지고 세우면 둥근 기둥 하나가 된다.
        for turn in (0..4).map(|n| Quat::from_rotation_y(n as f32 * FRAC_PI_2)) {
            for n in 0..count as u32 {
                rig.turned(HallShaft, Vec3::new(x, foot + n as f32 * tall, z), turn, Vec3::new(2.2, tall / 3.0, 2.2), hex(THEME.wall.1));
            }
            rig.turned(HallCapital, Vec3::new(x, top, z), turn, Vec3::new(4.0, 2.6, 4.0), hex(THEME.trim));
        }
    }
}

/// 물이 차는 자리를 양옆에서 받치는 수로의 옆벽과 기둥. 가운데는 비어 있어 떨어지는 것이 보인다.
fn aqueduct(out: &mut Vec<Instance>, at: f32) {
    for side in [-1.0, 1.0] {
        let mut rig = Rig { material: STONE, ..Rig::new(out, POOL + Vec3::new(at, 0.0, side * (WATER.y / 2.0 + 0.45)), Quat::IDENTITY) };
        rig.part(Box, [0.0, -1.7, 0.0], [WATER.x, 3.2, 0.6], THEME.wall.1);
        for x in [-8.0, 0.0, 8.0] {
            rig.part(Box, [x, -10.0, 0.0], [1.6, 14.0, 1.0], THEME.wall.1);
        }
        rig.material = STONE;
        rig.part(Box, [0.0, -3.2, 0.0], [WATER.x, 0.4, 0.9], THEME.trim);
    }
}

/// 골짜기를 건너는 두 줄의 다리. 바퀴의 테가 그 위를 구른다.
fn valley(out: &mut Vec<Instance>, at: f32) {
    let rail = -REACH - RIM;
    for z in [MIDDLE - TREAD, MIDDLE + TREAD] {
        let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::new(at - VALLEY / 2.0, rail, z), Quat::IDENTITY) };
        rig.part(Box, [0.0, -0.7, 0.0], [VALLEY + 3.0, 1.4, 1.5], THEME.wall.1);
        rig.material = STONE;
        rig.part(Box, [0.0, -0.05, 0.0], [VALLEY + 3.0, 0.3, 1.8], THEME.trim);
        let count = (VALLEY / 10.0) as i32;
        for n in 0..=count {
            let x = (n as f32 / count as f32 - 0.5) * (VALLEY - 2.0);
            rig.material = STONE;
            rig.part(Box, [x, -8.0, 0.0], [2.2, 14.0, 1.4], THEME.wall.1);
            rig.material = STONE;
            rig.part(Box, [x, -1.7, 0.0], [3.6, 0.7, 1.7], THEME.trim);
        }
    }
}

/// 테의 두께와, 한가운데에서 두 테까지.
const RIM: f32 = 0.45;
const TREAD: f32 = 3.9;

/// 틱마다 구르는 물레바퀴의 테와 살. 널과 가운데 발판은 여느 발판처럼 그린다.
pub fn scene(out: &mut Vec<Instance>, world: &World) {
    let Some((floor, wheel)) = world.level.floor.as_ref().and_then(|f| Some((f, f.wheel.as_ref()?))) else { return };
    let room = floor.room(wheel.axle());
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == room) {
        return;
    }
    let axle = wheel.axle() - Vec3::Y * 0.35;
    for side in [-1.0, 1.0] {
        let mut rig = Rig { material: WOOD, ..Rig::new(out, axle + Vec3::Z * side * TREAD, Quat::from_rotation_z(-wheel.angle())) };
        for n in 0..wheel::PLANKS * 2 {
            let turn = Quat::from_rotation_z(n as f32 * TAU / (wheel::PLANKS * 2) as f32);
            let long = REACH * TAU / (wheel::PLANKS * 2) as f32;
            rig.turned(Box, turn * Vec3::Y * REACH, turn, Vec3::new(long * 1.03, RIM * 2.0, 0.5), hex([0x6a5444, 0x5c4a3e][n % 2]));
            if n % 2 == 0 {
                rig.turned(Box, turn * Quat::from_rotation_z(FRAC_PI_2) * Vec3::Y * REACH / 2.0, turn * Quat::from_rotation_z(FRAC_PI_2), Vec3::new(0.34, REACH, 0.26), hex(0x74604c));
            }
        }
        rig.material = STONE;
        rig.turned(Cylinder, Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(2.4, 0.7, 2.4), hex(0x5d6b78));
    }
}

/// 길가의 촛대: 길이의 자리, 바닥, 깊이. 나가는 길에서는 양옆을 번갈아, 내리막에서는 남쪽에 선다.
const STANDS: [[f32; 3]; 85] = [
    [-92.0, 0.0, -11.2], [-82.0, 0.0, -11.2], [-92.0, 0.0, 3.9], [-81.2, 0.0, 3.9], [-86.5, 0.0, -11.2], [-86.5, 0.0, 3.9],
    [3.0, 0.0, 3.7], [11.0, 0.0, -11.2], [25.0, 0.0, -4.9], [28.0, 0.0, 3.7], [37.2, 0.0, -5.2], [42.0, 0.0, -11.2], [50.0, 0.0, 3.7], [60.0, 0.0, -11.2], [70.0, 0.0, 3.7], [79.0, 0.0, -11.2], [90.0, 0.0, 3.7], [97.0, 0.0, -11.2],
    [54.0, 2.4, -29.0], [72.0, 4.8, -32.0], [98.0, 6.8, -26.0], [117.5, 5.2, -33.0],
    [103.0, 5.2, -11.2], [117.0, 5.2, 3.7], [118.5, 5.2, -8.5], [139.0, 5.2, 3.7], [201.0, 5.2, -11.2], [203.0, 5.2, 3.7],
    [212.0, 10.4, 3.7], [218.0, 10.4, -11.2], [245.0, 10.4, -11.2], [245.0, 10.4, 3.9], [254.6, 10.4, 3.7],
    [266.0, 15.6, 3.7], [275.0, 15.6, -11.2], [286.0, 15.6, -11.2], [292.0, 15.6, 3.7],
    [299.5, 20.8, -11.2], [305.0, 20.8, 3.7], [316.4, 20.8, -11.0], [316.4, 20.8, 4.0], [321.0, 20.8, -11.2], [322.0, 20.8, 3.7], [337.0, 20.8, 3.7], [338.0, 20.8, -11.2],
    [146.0, 5.2, -8.5], [152.0, 5.2, 3.7], [164.5, 5.2, -8.5], [169.0, 5.2, 3.7], [181.0, 5.2, -8.5], [186.0, 5.2, 3.7], [196.0, 5.2, -8.5],
    [178.0, 5.2, 3.7], [280.0, 15.6, 3.7], [286.9, 15.6, -3.2], [286.9, 15.6, -8.8],
    [19.0, 0.0, 3.7], [35.0, 0.0, 3.7], [109.5, 5.2, -11.2],
    // 돌아오는 내리막
    [313.0, 18.4, 11.2], [274.5, 14.0, 11.2], [257.0, 13.5, 11.2], [240.0, 12.8, 11.2], [231.0, 10.7875, 11.2], [221.0, 8.2, 5.8], [199.0, 6.3, 11.2],
    [165.8, 2.6, 11.2], [158.0, 2.6, 5.8], [146.5, 2.3667, 5.8], [138.0, 1.8, 11.2], [129.0, 1.4, 11.2], [97.0, 1.19, 11.2], [87.0, 0.49, 11.2], [66.0, 0.0, 11.2],
    [326.0, 20.8, 11.2], [302.0, 16.0, 11.2], [266.0, 14.0, 11.2], [249.0, 12.8, 11.2], [210.0, 8.2, 11.2], [190.5, 4.4, 11.2], [153.0, 2.6, 11.2], [118.0, 1.4, 11.2], [76.0, 0.0, 11.2], [56.0, 0.0, 11.2], [34.0, 0.0, 11.2],
];

/// 서쪽을 보는 장미창. 뒤에서 달빛이 비친다.
pub(super) fn rose(out: &mut Vec<Instance>, at: Vec3, size: f32) {
    let turn = Quat::from_rotation_y(-FRAC_PI_2);
    let mut rig = Rig { material: BRICK, ..Rig::new(out, at, turn) };
    rig.turned(Rose, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), hex(THEME.trim));
    // 모형의 유리는 빨강과 노랑이 섞여 장난감 같다. 창살 뒤에 납줄을 두른 달빛의 원판을 댄다.
    let pane = Quat::from_rotation_x(FRAC_PI_2);
    rig.out.push(Instance { form: GLAZED, ..instance(Cylinder, at + turn * Vec3::Z * 0.03, turn * pane, Vec3::new(4.5 * size, 0.04, 4.5 * size), (hex(gothic::style(Place::Garden).panes[0]) * 1.7).extend(1.0), GLOW) });
}

/// 벽에 두르는 막힌 홍예. `at`은 밑의 가운데다.
pub(super) fn arcade(out: &mut Vec<Instance>, at: Vec3, turn: f32, wide: f32, tall: f32) {
    let mut rig = Rig { material: BRICK, ..Rig::new(out, at, Quat::from_rotation_y(turn)) };
    rig.turned(HallArcade, Vec3::ZERO, Quat::IDENTITY, Vec3::new(wide / 8.0, tall / 4.0, 0.7), hex(THEME.wall.1));
}

/// 부러져 나간 기둥의 밑동.
pub(super) fn column(out: &mut Vec<Instance>, at: Vec3, seed: f32, size: f32) {
    Rig { material: PLAIN, ..Rig::new(out, at, Quat::from_rotation_y(seed)) }.turned(BrokenColumn, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), Vec3::new(0.62, 0.68, 0.76));
}

/// 바닥과 같은 돌의 깨진 조각들. 밟을 것으로 보이지 않게 낮다.
pub(super) fn rubble(out: &mut Vec<Instance>, at: Vec3, size: f32) {
    let mut rig = Rig { material: STONE, ..Rig::new(out, at, Quat::IDENTITY) };
    for n in 0..9 {
        let seed = n * 7 + at.x.abs() as u32 * 3 + at.z.abs() as u32;
        let far = Quat::from_rotation_y(n as f32 * 2.4) * Vec3::X * (0.2 + random(seed) * 1.1) * size;
        let chip = (0.16 + random(seed + 1) * 0.3) * size;
        rig.turned(Crag, far + Vec3::Y * chip * 0.15, Quat::from_rotation_y(n as f32), Vec3::new(chip * 1.3, chip * 0.9, chip), Vec3::splat(0.75));
    }
}

/// 돌 위에 녹아 붙은 초 무더기. 심지의 자리는 `assets/dressing/ruins.py`의 candles와 같다.
pub(super) fn candles(out: &mut Vec<Instance>, at: Vec3, turn: f32) {
    const SIZE: f32 = 1.2;
    let (turn, color) = (Quat::from_rotation_y(turn), hex(gothic::style(Place::Garden).lamp));
    // 제 불빛에 바래 허연 접시로 보이지 않게 밀랍을 누른다.
    Rig::new(out, at, turn).turned(Candles, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(SIZE), Vec3::new(0.42, 0.38, 0.34));
    for tip in [[-0.07, 0.34, -0.05], [0.09, 0.24, -0.03], [0.0, 0.16, 0.09]] {
        gothic::flames(out, Cone, at + turn * Vec3::from(tip) * SIZE + Vec3::Y * 0.08, Quat::IDENTITY, Vec3::new(0.07, 0.17, 0.07), color);
    }
}

pub(super) fn stands(out: &mut Vec<Instance>, at: f32, spots: &[[f32; 3]]) {
    for &[x, y, z] in spots {
        gothic::candelabrum(out, Vec3::new(at + x, y, z), Quat::IDENTITY, hex(gothic::style(Place::Garden).lamp));
    }
}
