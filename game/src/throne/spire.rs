//! 둥근 옥좌의 방에 선 것들. 기둥 위의 둥근 뜰과 방 한가운데의 첨탑, 그 둘레의 세 단과 무지개 비탈, 화로가 두른 지붕이다.

use glam::{Quat, Vec3, Vec4};
use sim::World;
use sim::throne::spire::*;
use sim::castle::Place;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use super::{BRASS, LEAD, SEAT, THEME, seat, stained};
use crate::dressing::{gothic, heart};
use crate::fx;
use crate::models::{Rig, hex, instance, prop, random};
use crate::render::{BRICK, GLAZED, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

const FLOOR: u32 = THEME.floor.1;
const WALL: u32 = THEME.wall.1;
const TRIM: u32 = THEME.trim;
/// 기둥이 어둠 속으로 내려가는 깊이.
const DEEP: f32 = -28.0;
/// 둥근 테를 잇는 조각의 수. 이보다 적으면 가까이서 각이 보인다.
const ROUND: u32 = 60;

pub fn decor(out: &mut Vec<Instance>) {
    // 옥좌 뒤의 큰 홍예. 돌테 사이의 무지개는 납줄로 이은 색유리다.
    let bow = CENTER + Vec3::new(0.0, -8.0, -62.0);
    let first = out.len();
    super::rainbow(out, bow, 48.0, 1.5);
    let parts = (out.len() - first) / 7;
    for n in first..out.len() {
        let mut lead = out[n];
        lead.model.w_axis.z -= 0.1;
        (lead.color, lead.material) = (hex(LEAD).extend(1.0), PLAIN);
        out.push(lead);
        let pane = &mut out[n];
        pane.model.x_axis *= 0.93;
        pane.model.y_axis *= 0.86;
        pane.color = (stained(6 - (n - first) / parts) * 1.2).extend(1.0);
    }
    let mut rig = Rig { material: BRICK, ..Rig::new(out, bow, Quat::IDENTITY) };
    for (far, i) in [46.8, 58.2].into_iter().flat_map(|far| (0..36).map(move |i| (far, i))) {
        let turn = Quat::from_rotation_z(((i as f32 + 0.5) / 36.0 - 0.5) * PI);
        rig.turned(Box, turn * Vec3::Y * far, turn, Vec3::new(far * PI / 36.0 * 1.05, 1.1, 1.6), hex(TRIM));
    }
    seat(out, SEAT);
    rig = Rig { material: STONE, ..Rig::new(out, CENTER, Quat::IDENTITY) };

    // 아득한 밑의 바닥. 화로가 기둥의 발치를 비추어, 뜰이 허공이 아니라 방 안에 높이 선 것을 알린다.
    rig.turned(Cylinder, Vec3::new(0.0, DEEP + 1.0, 6.0), Quat::IDENTITY, Vec3::new(190.0, 1.0, 190.0), hex(WALL));
    let deep = Vec3::Y * (DEEP + 1.5);
    for (mid, far, count) in [(COURT, 26.0, 12), (Vec3::ZERO, 19.0, 8)] {
        for n in 0..count {
            let turn = Quat::from_rotation_y((n as f32 + 0.5) * TAU / count as f32);
            heart::put(rig.out, Brazier, CENTER + mid + deep + turn * Vec3::Z * far, turn, 2.6);
        }
        band(&mut rig, mid + deep, far - 3.0, 0.8, hex(0x5a545e));
    }
    for far in [54.0, 80.0] {
        band(&mut rig, deep + Vec3::Z * 6.0, far, 1.4, hex(0x5a545e));
    }
    rig.material = STONE;
    // 뜰. 구덩이에서 올라온 굵은 기둥이 받치고, 끝에는 초가 둘러 놓여 있다.
    let wide = COURT_ROUND * 2.0;
    rig.turned(Cylinder, COURT - Vec3::Y * 0.5, Quat::IDENTITY, Vec3::new(wide, 1.0, wide), hex(FLOOR));
    rig.turned(Cylinder, COURT - Vec3::Y * 1.6, Quat::IDENTITY, Vec3::new(wide * 0.94, 1.4, wide * 0.94), hex(WALL));
    pier(&mut rig, COURT - Vec3::Y * 2.2, 13.0, 12);
    coping(&mut rig, COURT, COURT_ROUND);
    band(&mut rig, COURT, 18.4, 0.25, hex(BRASS));
    inlay(&mut rig, COURT, 9.0);
    rim(&mut rig, COURT, COURT_ROUND, 24);

    // 들어서는 단과 뜰을 잇는 길
    let half = PORCH[1];
    slab(&mut rig, PORCH[0], Vec3::new(half.x, 0.0, half.z));
    slab(&mut rig, Vec3::new(-20.8, 0.0, PORCH[0].z), Vec3::new(1.4, 0.0, 2.5));

    // 첨탑. 창과 버팀벽이 여덟 쪽으로 나고, 위로 갈수록 벌어져 지붕을 받친다.
    rig.material = STONE;
    rig.part(Cylinder, [0.0, (ROOF - 24.0) / 2.0, 0.0], [SPIRE * 2.0, ROOF + 24.0, SPIRE * 2.0], WALL);
    for y in [-1.0, 5.4, 11.4, 17.4] {
        rig.part(Cylinder, [0.0, y, 0.0], [SPIRE * 2.0 + 0.9, 0.6, SPIRE * 2.0 + 0.9], TRIM);
    }
    for n in 0..5 {
        let t = n as f32 / 4.0;
        let far = SPIRE + 0.4 + (CROWN - SPIRE - 0.6) * t * t;
        rig.part(Cylinder, [0.0, ROOF - 4.6 + n as f32 * 0.9, 0.0], [far * 2.0, 1.0, far * 2.0], [TRIM, WALL][n % 2]);
    }
    for n in 0..8 {
        let turn = Quat::from_rotation_y((n as f32 + 0.5) * FRAC_PI_4);
        for (y, tall) in [(-9.0, 5.0), (0.6, 3.6), (6.8, 3.6), (12.8, 3.6)] {
            let glow = hex(0x9a5a6a).lerp(hex(0xffb868), 0.35);
            gothic::window(rig.out, CENTER + turn * Vec3::Z * (SPIRE - 0.05) + Vec3::Y * y, turn, [1.8, tall], TRIM, Some(glow));
        }
        let side = Quat::from_rotation_y(n as f32 * FRAC_PI_4);
        gothic::pillar(rig.out, CENTER + side * Vec3::Z * (SPIRE - 0.1) - Vec3::Y * 16.0, side, 20.8, true, TRIM);
    }
    // 단마다 첨탑의 벽에 등을 한 쌍씩 단다. 창과 기둥의 사이다.
    for (way, y) in [(Vec3::Z, 3.6), (Vec3::NEG_X, 9.6), (Vec3::NEG_Z, 15.6), (Vec3::X, 19.8)] {
        for lean in [-35f32, 35.0] {
            let turn = Quat::from_rotation_y(way.x.atan2(way.z) + lean.to_radians());
            gothic::lamp(rig.out, CENTER + turn * Vec3::Z * (SPIRE - 0.05) + Vec3::Y * y, turn, 0.0, gothic::style(Place::Throne).lamp);
        }
    }

    // 세 단. 구덩이에서 올라온 두 기둥이 받친다.
    for (mid, turn) in LANDINGS {
        let spin = Quat::from_rotation_y(turn);
        slab(&mut rig, mid, (spin * Vec3::new(LANDING.x, 0.0, LANDING.y)).abs());
        let out_way = (mid * Vec3::new(1.0, 0.0, 1.0)).normalize();
        for side in [-7.0, 7.0] {
            pier(&mut rig, mid - out_way * 4.5 + Vec3::Y.cross(out_way) * side - Vec3::Y * 1.55, 0.9, 4);
        }
    }

    // 지붕과, 그 둘레의 기둥에 얹은 화로
    let roof = Vec3::Y * ROOF;
    rig.material = STONE;
    rig.turned(Cylinder, roof - Vec3::Y * 0.4, Quat::IDENTITY, Vec3::new(CROWN * 2.0, 0.8, CROWN * 2.0), hex(WALL));
    rig.turned(Cylinder, roof - Vec3::Y * 0.19, Quat::IDENTITY, Vec3::new(CROWN * 1.5, 0.4, CROWN * 1.5), hex(FLOOR));
    band(&mut rig, roof, CROWN * 0.76, 0.25, hex(BRASS));
    coping(&mut rig, roof, CROWN);
    inlay(&mut rig, roof, 8.0);
    for at in points() {
        let turn = Quat::from_rotation_y((-at.x).atan2(-at.z));
        // 부딪히는 둘레 안에 다발기둥 넷을 모으고, 화로를 받칠 갓돌을 얹는다.
        rig.material = BRICK;
        for n in 0..4 {
            let side = turn * Quat::from_rotation_y(n as f32 * FRAC_PI_2);
            for (shape, y, tall) in [(HallBase, 0.0, 1.0), (HallShaft, 0.8, 0.8), (HallCapital, 3.9, 1.0)] {
                rig.turned(shape, at + side * Vec3::Z * 0.28 + Vec3::Y * y, side, Vec3::new(1.0, tall, 1.0), hex(TRIM));
            }
        }
        rig.material = STONE;
        rig.turned(Cylinder, at + Vec3::Y * 3.9, turn, Vec3::new(POINT[1] * 2.1, 0.2, POINT[1] * 2.1), hex(TRIM));
        // `heart::put`은 바닥에 빛 웅덩이를 깔아, 좁은 기둥 위에서는 허공에 뜬 판이 된다.
        let bowl = CENTER + at + Vec3::Y * 4.0;
        prop(rig.out, Brazier, bowl, turn, 1.7);
        fx::sprite(rig.out, bowl + Vec3::Y * 2.2, 2.4, (hex(gothic::style(Place::Throne).lamp), 0.6), (0, 0.0, 0.0));
    }

    // 천장을 받치는 거대한 기둥과, 그것을 두른 촛불의 테. 싸움터의 화면이 서는 자리보다 멀다.
    for (x, z) in [(-60.0, -24.0), (60.0, -24.0), (-60.0, 32.0), (60.0, 32.0)] {
        pier(&mut rig, Vec3::new(x, 62.0, z), 3.0, 6);
        for y in [16.0, 40.0] {
            let at = CENTER + Vec3::new(x, y, z);
            rig.out.push(instance(Chandelier, at, Quat::IDENTITY, Vec3::splat(5.4), Vec4::ONE, PLAIN));
            gothic::flames(rig.out, Flames, at, Quat::IDENTITY, Vec3::splat(5.4), hex(gothic::style(Place::Throne).lamp));
        }
    }
    // 옥좌의 양옆에 높이 매단 샹들리에
    for x in [-30.0, 30.0] {
        let (hook, turn) = (CENTER + Vec3::new(x, 46.0, -50.0), Quat::IDENTITY);
        rig.out.push(instance(HallGreatChandelier, hook, turn, Vec3::splat(2.5), Vec4::ONE, PLAIN));
        rig.out.push(instance(Cylinder, hook.with_y((hook.y + 64.0) / 2.0), turn, Vec3::new(0.2, 64.0 - hook.y, 0.2), hex(0x2c2a30).extend(1.0), PLAIN));
        gothic::flames(rig.out, HallGreatFlames, hook, turn, Vec3::splat(2.5), hex(gothic::style(Place::Throne).lamp));
    }
}

/// `top`까지 구덩이에서 올라온 둥근 기둥. `count`개의 다발기둥이 둘러 있다.
pub(super) fn pier(rig: &mut Rig, top: Vec3, far: f32, count: u32) {
    let foot = DEEP - rig.at.y;
    rig.material = STONE;
    rig.turned(Cylinder, top.with_y((top.y + foot) / 2.0), Quat::IDENTITY, Vec3::new(far * 2.0, top.y - foot, far * 2.0), hex(WALL));
    for n in 0..count {
        let turn = Quat::from_rotation_y(n as f32 * TAU / count as f32);
        gothic::pillar(rig.out, rig.at + top.with_y(foot) + turn * Vec3::Z * far, turn, rig.at.y + top.y - 0.2, true, TRIM);
    }
}

/// 둥근 땅의 끝에 두른 갓돌. 밑의 원기둥은 열여덟 모라 가까이서 각이 보인다.
fn coping(rig: &mut Rig, mid: Vec3, far: f32) {
    rig.material = STONE;
    for i in 0..ROUND {
        let turn = Quat::from_rotation_y(i as f32 * TAU / ROUND as f32);
        rig.turned(Box, mid + turn * Vec3::X * (far - 0.45) - Vec3::Y * 0.48, turn, Vec3::new(0.9, 1.02, far * TAU / ROUND as f32), hex(TRIM));
    }
}

/// 바닥의 가운데에 새긴 둥근 문양과 그 테.
fn inlay(rig: &mut Rig, mid: Vec3, far: f32) {
    band(rig, mid, far, 0.18, hex(BRASS));
    rig.material = STONE;
    rig.turned(Medallion, mid + Vec3::Y * 0.015, Quat::IDENTITY, Vec3::new(far * 0.94, 1.0, far * 0.94), hex(TRIM));
}

/// 바닥에 두른 얇은 테. `far`는 바깥 반지름이다.
fn band(rig: &mut Rig, mid: Vec3, far: f32, wide: f32, color: Vec3) {
    rig.material = PLAIN;
    for i in 0..ROUND {
        let turn = Quat::from_rotation_y(i as f32 * TAU / ROUND as f32);
        rig.turned(Box, mid + turn * Vec3::X * (far - wide / 2.0) + Vec3::Y * 0.02, turn, Vec3::new(wide, 0.05, far * TAU / ROUND as f32 * 1.02), color);
    }
}

/// 둥근 땅의 끝을 알리는 초.
fn rim(rig: &mut Rig, mid: Vec3, far: f32, count: u32) {
    for i in 0..count {
        let turn = Quat::from_rotation_y((i as f32 + 0.5) * TAU / count as f32);
        let foot = rig.at + mid + turn * Vec3::X * (far - 0.4);
        prop(rig.out, Candles, foot, turn, 1.4);
        // 초 끝의 자리는 assets/dressing/ruins.py의 candles와 같다.
        for stub in [[-0.07, 0.34, -0.05], [0.09, 0.24, -0.03], [0.0, 0.16, 0.09]] {
            let tip = foot + turn * Vec3::from(stub) * 1.4 + Vec3::Y * 0.09;
            gothic::flames(rig.out, Ball, tip, turn, Vec3::new(0.07, 0.17, 0.07), hex(gothic::style(Place::Throne).lamp));
        }
    }
}

/// 놋쇠 테를 두른 네모난 단. `half`는 윗면의 반쪽이다.
fn slab(rig: &mut Rig, mid: Vec3, half: Vec3) {
    rig.material = STONE;
    rig.turned(Box, mid - Vec3::Y * 0.45, Quat::IDENTITY, Vec3::new(half.x * 2.0, 0.9, half.z * 2.0), hex(FLOOR));
    rig.turned(Box, mid - Vec3::Y * 1.2, Quat::IDENTITY, Vec3::new(half.x * 1.86, 0.7, half.z * 1.86), hex(TRIM));
    rig.material = PLAIN;
    for side in [-1.0, 1.0] {
        rig.turned(Box, mid + Vec3::new(side * half.x, -0.1, 0.0), Quat::IDENTITY, Vec3::new(0.24, 0.22, half.z * 2.0 + 0.3), hex(BRASS));
        rig.turned(Box, mid + Vec3::new(0.0, -0.1, side * half.z), Quat::IDENTITY, Vec3::new(half.x * 2.0 + 0.3, 0.22, 0.24), hex(BRASS));
    }
    // 놋쇠 띠 밑을 깎은 돌띠로 두른다.
    for k in 0..4 {
        let turn = Quat::from_rotation_y(k as f32 * FRAC_PI_2);
        let (wide, deep) = if k % 2 == 0 { (half.x, half.z) } else { (half.z, half.x) };
        let at = |side: f32| rig.at + mid + turn * Vec3::new(side * wide, -0.2, deep);
        let (from, to) = (at(-1.0), at(1.0));
        gothic::row(rig.out, Cornice, from, to, turn, TRIM);
    }
}

/// 납줄로 이은 색유리 한 장.
fn pane(out: &mut Vec<Instance>, at: Vec3, turn: Quat, size: Vec3, color: Vec3) {
    out.push(Instance { form: GLAZED, ..instance(Box, at, turn, size, (color * 1.5).extend(1.0), GLOW) });
}

/// 마지막 문의 `k`번째 초의 심지. 문턱에서 잰다. 자리는 `banquet.py`의 HERSE와 같다.
fn wick(k: usize) -> Vec3 {
    Vec3::new(-0.5, 2.3 + 0.55, 0.0) + Quat::from_rotation_x((k as f32 - 3.0) * 0.5) * Vec3::Y * 3.6
}

/// 마지막 문의 `k`번째 불이 `still`틱의 고요 뒤에 남은 만큼. 바깥부터 꺼지고 가운데의 하나는 끝까지 탄다.
fn left(k: usize, still: u32) -> f32 {
    let turn = [0, 2, 4, 6, 5, 3, 1][k] as f32;
    if k == 3 { 1.0 } else { (turn + 1.0 - 6.2 * (still as f32 / HUSH as f32).min(1.0)).clamp(0.0, 1.0) }
}

/// 틱마다 움직이는 것: 무지개 비탈과 그 사이의 자리, 지붕 둘레로 펼쳐지는 무지개.
pub fn scene(out: &mut Vec<Instance>, world: &World, time: f32) {
    let Some(floor) = world.level.floor.as_ref() else { return };
    let room = floor.room(CENTER);
    if !world.players.iter().flatten().any(|p| floor.room(p.pos) == room) {
        return;
    }
    let shake = |n: usize| Vec3::new((time * 71.0 + n as f32).sin(), (time * 93.0).sin(), (time * 83.0).cos()) * 0.07;
    let boxes = |from: usize, to: usize| {
        let pieces = floor.stage.pieces.iter().enumerate().skip(from).take(to - from).filter(|(_, p)| p.part < 1.0);
        pieces.flat_map(|(n, p)| p.boxes(&world.level).map(move |b| (n, b, if p.shakes() { shake(n) } else { Vec3::ZERO })))
    };
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for (n, b, off) in boxes(0, 8) {
        // 일곱 빛깔이 지붕에서 바깥으로 차례로 펼쳐진다.
        let wide = b.half.x * 2.0 / 7.0;
        rig.material = PLAIN;
        rig.turned(Box, b.center + off + b.rot * Vec3::Y * (b.half.y - 0.16), b.rot, Vec3::new(b.half.x * 2.0, 0.24, b.half.z * 2.0), hex(LEAD));
        for k in 0..7 {
            let at = b.center + off + b.rot * Vec3::new((k as f32 - 3.0) * wide, b.half.y - 0.12, 0.0);
            // 바깥으로 갈수록 넓은 조각이라 안쪽은 겹치지 않게 줄인다.
            let long = b.half.z * 2.0 * (CROWN - 0.6 + (k as f32 + 1.0) * wide) / BOW - 0.2;
            let shine = 0.90 + 0.10 * (time * 1.5 - k as f32 * 0.5 + n as f32 * 0.4).sin();
            pane(rig.out, at, b.rot, Vec3::new(wide - 0.12, 0.24, long), stained(6 - k) * shine);
        }
        rig.turned(Box, b.center + off + b.rot * Vec3::new(b.half.x, b.half.y - 0.1, 0.0), b.rot, Vec3::new(0.3, 0.4, b.half.z * 2.0), hex(BRASS));
        // 이웃한 조각과 맞닿는 금은 놋쇠 살로 물린다.
        let mid = (CROWN - 0.6 + BOW) / 2.0;
        let spoke = b.rot * Quat::from_rotation_y(PI / 16.0);
        rig.turned(Box, b.center + off - b.rot * Vec3::X * mid + spoke * Vec3::new(mid + 0.2, b.half.y - 0.12, 0.0), spoke, Vec3::new(b.half.x * 2.0 + 0.4, 0.28, 0.34), hex(BRASS));
    }
    for (n, b, off) in boxes(8, 13) {
        let wide = b.half.x * 2.0 / 7.0;
        rig.material = PLAIN;
        rig.turned(Box, b.center + off + b.rot * Vec3::Y * (b.half.y - 0.19), b.rot, Vec3::new(b.half.x * 2.0, 0.3, b.half.z * 2.0), hex(LEAD));
        let rows = (b.half.z / 1.1).round();
        for i in 1..rows as u32 {
            let at = b.rot * Vec3::new(0.0, b.half.y, (i as f32 / rows * 2.0 - 1.0) * b.half.z);
            rig.turned(Box, b.center + off + at, b.rot, Vec3::new(b.half.x * 2.0, 0.02, 0.12), hex(LEAD));
        }
        for k in 0..7 {
            let at = b.center + off + b.rot * Vec3::new((k as f32 - 3.0) * wide, b.half.y - 0.15, 0.0);
            pane(rig.out, at, b.rot, Vec3::new(wide - 0.12, 0.3, b.half.z * 2.0), stained(k));
        }
        // 위로 흐르는 빛이 오를 쪽을 알린다. 비탈의 위는 언제나 -z다.
        for i in 0..6 {
            let z = b.half.z - (i as f32 / 6.0 * b.half.z * 2.0 + time * 6.0 + n as f32).rem_euclid(b.half.z * 2.0);
            for side in [-1.0, 1.0] {
                let at = b.center + off + b.rot * Vec3::new(side * (0.5 + 0.35 * i as f32), b.half.y + 0.16, z);
                let glow = (z / b.half.z).mul_add(-z / b.half.z, 1.0);
                fx::trail(rig.out, at, b.rot * Vec3::NEG_Z, (0.22, 2.6), (hex(0xffd9a0), glow), (n * 7 + i) as u32);
                fx::sprite(rig.out, at, 0.34, (hex(0xffb45a), glow), (1, i as f32 / 6.0, 0.0));
            }
        }
        rig.material = PLAIN;
        for side in [-1.0, 1.0] {
            rig.turned(Box, b.center + off + b.rot * Vec3::new(side * b.half.x, 0.1, 0.0), b.rot, Vec3::new(0.24, 1.3, b.half.z * 2.0), hex(BRASS));
        }
    }
    for (_, b, off) in boxes(13, 17) {
        slab(&mut rig, b.center + off + Vec3::Y * b.half.y, b.half);
    }
    // 마지막 문을 두른 일곱 불. 가만히 서면 양 끝에서부터 하나씩 연기로 꺼져 꼭대기의 한 불만 남는다.
    if let (Some(gate), Some(b)) = (floor.stage.gate, &floor.boss) && b.hp <= 0.0 && floor.signed {
        rig.out.push(instance(HushHerse, gate - Vec3::X * 0.5, Quat::from_rotation_y(-FRAC_PI_2), Vec3::ONE, Vec3::splat(1.5).extend(1.0), PLAIN));
        for k in 0..7 {
            let (at, own) = (gate + wick(k), hex(super::RAINBOW[k]));
            let lit = left(k, floor.throne.still);
            if lit > 0.0 {
                let size = 1.5 * lit.sqrt();
                fx::sprite(rig.out, at + Vec3::Y * size * 0.34, size, (own * own, 1.2), (14, k as f32 / 7.0, 0.0));
                fx::sprite(rig.out, at + Vec3::Y * 0.3, 2.2, (own, 0.45 * lit), (0, 0.0, 0.0));
            } else {
                let part = (time * 0.7 + k as f32 * 0.3).fract();
                fx::puff(rig.out, at + Vec3::Y * (0.2 + 0.6 * part), 0.5, Vec3::splat(0.34), (k as u32, part));
            }
        }
        // 멈추어 설 자리는 문 앞의 빛 웅덩이다. 고요할수록 좁아진다.
        let still = (floor.throne.still as f32 / HUSH as f32).min(1.0);
        fx::floor(rig.out, gate + Vec3::new(-1.8, 0.07, 0.0), 6.5 - 3.5 * still, (hex(0xffe2b0), 0.35 + 0.45 * still), (3, 0.0));
    }
    // 뜰에서 피어오르는 꽃잎
    for i in 0..10 {
        let rise = (time * 0.05 + random(i + 32_000)).fract();
        let turn = Quat::from_rotation_y(random(i + 32_100) * TAU + time * 0.2);
        let at = CENTER + turn * Vec3::X * (15.0 + random(i + 32_200) * 14.0) + Vec3::Y * rise * (ROOF + 10.0);
        rig.material = GLOW;
        rig.turned(Petal, at, turn * Quat::from_rotation_x(time + i as f32), Vec3::splat(0.45), hex(0xcfc4d6));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seven_fires_go_out_from_the_ends() {
        let lit = |still: u32| (0..7).map(|k| left(k, still) > 0.0).collect::<Vec<_>>();
        assert_eq!(lit(0), [true; 7]);
        assert_eq!(lit(HUSH / 2), [false, false, true, true, true, true, false]);
        assert_eq!(lit(HUSH), [false, false, false, true, false, false, false]);
    }
}
