//! 째깍의 무대. 시계탑의 꼭대기에 누운 커다란 시계판과 서로 반대로 도는 두 고리, 종 기둥, 다리가 되는 바늘.

use glam::{Quat, Vec3};
use sim::World;
use sim::arena::Piece;
use sim::castle::Place;
use sim::clock::face::{GROOVE, HUB, INNER, LAP, PILLAR, PORCH, RIM};
use sim::garden::hill::spot;
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, TAU};

use super::IRON;
use crate::fx;
use crate::dressing::gothic;
use crate::models::{Rig, hex};
use crate::render::{Instance, PLAIN, STONE};
use crate::shapes::Shape::*;

/// 달빛이 센 무대에서 테가 예고보다 눈에 띄지 않게 묵은 놋쇠로 둔다.
const BRASS: u32 = 0x8a6c34;

/// 물결이 나올 쪽을 알리는 테의 반지름.
pub const EDGE: f32 = RIM - 0.6;
const WALL: u32 = 0x82868c;
const TRIM: u32 = 0xaeb0b4;
/// 안쪽 고리의 두 돌빛.
const INLAY: [u32; 2] = [0x665f56, 0x5b554d];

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
    rig.part(FaceHub, [0.0; 3], [1.0; 3], 0xffffff);
    // 판을 받친 탑. 홈과 떨어진 자리로 내려다보인다.
    rig.material = STONE;
    rig.part(Cylinder, [0.0, -24.6, 0.0], [wide * 0.8, 45.0, wide * 0.8], WALL);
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
        for mut b in piece.boxes(&world.level) {
            if piece.post.is_none() && piece.phases.start == 0 {
                // 안으로 뻗어 둔 몫은 밟히기만 하고, 보이기로는 홈을 남긴다.
                let cut = (if n == 0 { HUB } else { INNER }) * (1.0 - LAP) + GROOVE;
                b.half.x -= cut / 2.0;
                b.center += b.rot * Vec3::X * cut / 2.0;
            }
            let mut rig = Rig::new(out, b.center + Vec3::Y * b.half.y + shake(piece, n), b.rot * Quat::from_rotation_z(piece.part * 0.4));
            match () {
                _ if piece.post.is_some() => {
                    // 달빛에 윗면이 하얗게 날아가지 않게 누른다.
                    rig.lucent(FacePost, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::splat(0.75));
                    // 박힌 기둥의 윗면은 바닥이 되므로 지붕은 내려가는 만큼 접힌다.
                    let stands = ((rig.at.y - center.y) / PILLAR[2]).clamp(0.0, 1.0);
                    if stands > 0.1 {
                        rig.lucent(FaceCrown, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, stands, 1.0), Vec3::ONE);
                    }
                }
                _ if n == 0 => rig.lucent(FaceInner, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE),
                _ if piece.phases.start > 0 => rig.lucent(FaceHand, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE),
                _ => rig.lucent(FaceOuter, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE),
            }
            if piece.shakes() {
                // 떨어질 시각은 붉은 금으로 미리 알린다.
                fx::doom(rig.out, rig.at, rig.rot, b.half, (b.center - center).with_y(0.0).length());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::clock::face::BRIDGE;
    use std::f32::consts::PI;

    /// 구운 칸의 치수가 밟는 치수와 같고, 윗면 위로 3cm를 넘는 것은 기둥뿐이다.
    #[test]
    fn the_baked_dial_is_the_one_you_walk_on() {
        let meshes = crate::shapes::build();
        let bounds = |shape: crate::shapes::Shape| {
            let points = meshes.ranges[shape as usize].clone().map(|v| meshes.vertices[v as usize].position);
            points.fold((Vec3::MAX, Vec3::MIN), |(low, high), p| (low.min(p), high.max(p)))
        };
        let slope = (PI / 16.0).tan();
        for (shape, half) in [(FaceInner, Vec3::new((INNER - HUB - GROOVE) / 2.0, 0.0, INNER * slope)), (FaceOuter, Vec3::new((RIM - INNER - GROOVE) / 2.0, 0.0, RIM * slope))] {
            let (low, high) = bounds(shape);
            assert!((high.x - half.x).abs() < 0.05 && (low.x + half.x).abs() < 0.05 && (high.z - half.z).abs() < 0.05, "{low} {high}");
        }
        let (_, hand) = bounds(FaceHand);
        assert!((hand.x - (BRIDGE[1] - BRIDGE[0]) / 2.0).abs() < 0.05 && (hand.z - BRIDGE[2]).abs() < 0.05);
        let (post, _) = bounds(FacePost);
        assert!((post.y + PILLAR[2]).abs() < 0.05 && post.x > -PILLAR[1] * 1.2);
        assert!([FaceHub, FaceInner, FaceOuter, FaceHand].into_iter().all(|s| bounds(s).1.y <= 0.035));
    }
}
