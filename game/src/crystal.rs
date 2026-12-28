//! 물에 잠긴 예배당의 장식과 보스 반짝.

pub mod ballroom;
pub mod falls;
pub mod light;
pub mod moon;
pub mod rain;
pub mod well;
pub mod whale;
pub mod works;

use glam::{Mat4, Quat, Vec3, Vec4};
use sim::castle::Place;
use sim::boss::{Boss, Hazard, Prop, PropKind, RING_WIDTH};
use sim::crystal::floor::{CURTAIN, FALLS, GLASS, RAIN, ROSE, SPANS, UNDER, YARD, at};
use sim::crystal::{curtain, glass, rose, yard};
use sim::crystal::ballroom::ground;
use sim::crystal::{BITE, MIRROR_STOP, act, sweep};
use sim::level::Level;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::gothic;
use crate::{devices, fx, golem};
use crate::models::{Rig, Theme, hex, instance, random};
use crate::rooms::dress;
use crate::render::{BRICK, CRYSTAL, GLOW, Instance, LUCENT, PLAIN, STONE, WOOD};
use crate::shapes::Shape::{self, *};

pub const THEME: Theme = Theme {
    floor: (STONE, 0x9ea6a8),
    wall: (STONE, 0x7e868a),
    hedge: (STONE, 0x646c70),
    trim: 0xaeb4b6,
    cloths: [0x2c5a60, 0x4a3f6c, 0x3a4668, 0x5a4c6c, 0x34566c],
    green: false,
};

/// 보스의 수정과 나비
const GEMS: [u32; 4] = [0x6ff0e6, 0xff8fd0, 0xa98bff, 0x7fd4ff];
/// 장식의 수정. 대시로 깨는 하늘빛 수정과 헷갈리지 않게 보랏빛이다.
const GEODES: [u32; 4] = [0x6f6a9c, 0x7c6a90, 0x62709c, 0x6a5c90];
const VELVET: [u32; 3] = [0x1c4a50, 0x26384a, 0x302c50];

/// `assets/dressing/conservatory.py`가 `REACH`로 찍어 주는 부품의 본래 크기.
fn reach(shape: Shape) -> Vec3 {
    let [x, y, z] = match shape {
        Drape => [0.765, 3.549, 0.266],
        CurtainRod => [4.070, 0.440, 0.313],
        Tassel => [0.455, 1.022, 0.487],
        SunRelief => [2.700, 0.090, 2.700],
        MoonRelief => [2.450, 0.085, 2.450],
        RoseInlay => [4.600, 0.046, 4.600],
        LilyPads => [1.049, 0.295, 0.931],
        Kerb => [0.992, 0.055, 0.130],
        Jamb => [0.270, 3.000, 0.315],
        LionSpout => [0.810, 1.681, 0.608],
        Foam => [1.178, 0.587, 0.808],
        Geode => [0.678, 1.299, 0.523],
        Shard => [0.481, 0.500, 0.489],
        Climber => [0.477, 3.259, 0.255],
        GreatRose => [0.989, 0.944, 0.606],
        Briar => [0.615, 4.009, 0.568],
        WallTuft => [0.657, 0.567, 0.535],
        Fanlight => [6.740, 5.312, 0.220],
        FanlightGlass => [5.400, 4.140, 0.000],
        Cresting => [1.800, 0.640, 0.035],
        Bracket => [0.050, 0.540, 0.454],
        LookingFrame => [1.347, 2.285, 0.256],
        LookingFoot => [0.681, 0.361, 0.374],
        Wing => [0.460, 0.036, 0.460],
        WaterRibbon => [0.150, 5.000, 0.335],
        TurfFringe => [0.935, 0.559, 0.130],
        Coping => [0.968, 0.429, 0.084],
        _ => unreachable!("온실의 부품이 아니다"),
    };
    Vec3::new(x, y, z)
}

/// 온실의 부품을 본래 크기의 `size`배로 놓는다.
pub fn piece(rig: &mut Rig, shape: Shape, at: Vec3, turn: Quat, size: Vec3, tint: Vec3) {
    rig.turned(shape, at, turn, reach(shape) * size, tint);
}

/// 바위를 쪼개고 자란 수정 무리.
fn gems(rig: &mut Rig, at: Vec3, size: f32, seed: u32) {
    // 같은 무리라도 뒤집고 키를 달리해 되풀이로 보이지 않게 한다.
    let own = random(at.x.abs() as u32 * 31 + at.y.abs() as u32 * 7 + seed);
    let (flip, tall) = (if own < 0.5 { -1.0 } else { 1.0 }, 0.75 + (own * 7.0).fract() * 0.6);
    piece(rig, Geode, at, Quat::from_rotation_y((random(seed) - 0.5) * 1.6), Vec3::new(flip, tall, 1.0) * size * 1.1, hex(GEODES[seed as usize % 4]));
    rig.out.last_mut().expect("방금 넣었다").form = LUCENT;
}

/// 벽 너머로 고개를 내민 커다란 장미. `face`는 앞을 돌린 각도고, 줄기는 마디를 이어 `long`만큼 내린다.
fn bloom(rig: &mut Rig, at: Vec3, face: f32, size: f32, long: f32, color: u32) {
    // 마디 하나는 4m다.
    let thick = size * 0.42;
    let count = (long / thick / 4.0).ceil();
    for i in 0..count as u32 {
        let foot = at - Vec3::Y * i as f32 * thick * 4.0 - Quat::from_rotation_y(face) * Vec3::Z * 0.3 * size;
        piece(rig, Briar, foot, Quat::from_rotation_y(at.x + i as f32), Vec3::splat(thick), Vec3::ONE);
    }
    piece(rig, GreatRose, at, Quat::from_rotation_y(face) * Quat::from_rotation_x(0.25) * Quat::from_rotation_z(at.x), Vec3::splat(size), hex(color) * 1.7);
}

/// 벽에 난 뾰족창. `at`은 벽 겉면에서 유리의 가운데다.
fn window(rig: &mut Rig, at: Vec3, size: [f32; 2], color: u32) {
    gothic::window(rig.out, rig.at + rig.rot * (at - Vec3::Z * 0.06), rig.rot, size, STONES, Some(hex(color)));
}

/// 갈라진 위층의 밑에 걸려 아래의 두 복도를 덮는 굽은 벽돌 천장. 동쪽 끝의 한 칸은 옆에서 보는 화면이라 비운다.
fn vaults(out: &mut Vec<Instance>) {
    // 비탈의 밑면에서 천장의 꼭대기까지와, 거기서 천장이 시작되는 데까지. 크기는 `brick.py`에 있다.
    const CROWN: f32 = 0.75;
    const RISE: f32 = 3.6;
    let turn = 2.0 * (15.0 / curtain::BEND).asin() / 6.0;
    let crown = |side: f32, angle: f32| {
        let p = curtain::ramp(side, 111.0 + curtain::BEND * angle.sin());
        at(CURTAIN, p.x, p.y - CROWN, p.z)
    };
    let color = Vec4::new(1.0, 1.0, 1.0, 1.0);
    for side in [-1.0f32, 1.0] {
        // 모형의 -z가 도는 쪽의 바깥을 본다.
        let face = |angle: f32| Quat::from_rotation_y(if side < 0.0 { -angle } else { PI + angle });
        for k in 0..5 {
            let angle = turn * (k as f32 - 2.5);
            let c = crown(side, angle);
            // 기둥과 벽은 곧게 두고 높이만 비탈을 따라 민다.
            let slope = -0.2 * angle.signum();
            let lean = Mat4::from_cols(Vec4::new(1.0, slope, 0.0, 0.0), Vec4::Y, Vec4::Z, Vec4::W);
            let mut bay = instance(BrickArc, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, color, BRICK);
            bay.model = Mat4::from_translation(c) * lean * Mat4::from_quat(face(angle));
            out.push(bay);
        }
        for k in 0..6 {
            let angle = turn * (k as f32 - 3.0);
            let c = crown(side, angle);
            let way = Vec3::new(angle.sin(), 0.0, side * angle.cos());
            for edge in [-1.0f32, 1.0] {
                // 마지막 눈을 비추는 화면을 가릴 남쪽 안의 둘은 비운다.
                if side > 0.0 && edge < 0.0 && k > 3 {
                    continue;
                }
                out.push(instance(BrickFoot, c + way * edge * RISE - Vec3::Y * RISE, face(angle), Vec3::ONE, color, BRICK));
            }
        }
    }
}

/// 물길 가에 두른 돌. `from`에서 `to`까지다.
fn kerbs(rig: &mut Rig, from: Vec3, to: Vec3) {
    let way = to - from;
    let count = (way.length() / 2.0).round().max(1.0);
    let turn = Quat::from_rotation_arc(Vec3::X, way.normalize());
    for i in 0..count as u32 {
        piece(rig, Kerb, from + way * (i as f32 + 0.5) / count, turn, Vec3::new(way.length() / count / 2.0, 1.0, 1.0), Vec3::ONE);
    }
}

/// 창과 기둥의 돌, 낡은 쇠붙이.
const STONES: u32 = 0xb0b8bc;
const IRON: u32 = 0x6e6656;
const PANES: [u32; 3] = [0x4f9ca8, 0x468c9a, 0x5a9ca6];
/// 장미 다리의 끝에 걸린 큰 창의 반지름.
const GREAT: f32 = 13.0;
/// 장미창의 유리. 모형이 제 빨강과 노랑을 지녀, 붉은빛을 걷어 청록과 감청만 남긴다.
pub const ROSE_GLASS: Vec3 = Vec3::new(0.015, 0.22, 0.52);
/// 물은 어두워야 과일과 수정 스위치보다 먼저 눈에 띄지 않는다.
const WATER: u32 = 0x24646e;

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    dress(out, level, &THEME);
    // 천장의 들보는 물에 젖어 검게 삭았다.
    out.iter_mut().filter(|i| i.material == WOOD).for_each(|i| i.color = hex(0x3a3c40).extend(1.0));
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    // 북쪽 벽의 겉면에서 유리를 띄운 자리
    let back = |room: usize| level.deep(room)[0] + 0.06;
    for (n, x) in [11.0, 27.5, 64.0, 78.0, 106.0].into_iter().enumerate() {
        gems(&mut rig, at(YARD, x, 0.0, back(YARD) + 0.74), 1.1, n as u32);
    }

    light::decor(rig.out, level, YARD, 0.0, &[YardStoneA, YardStoneB]);
    light::decor(rig.out, level, CURTAIN, 8.0, &[CurtainStoneA, CurtainStoneB, CurtainStoneC]);
    light::decor(rig.out, level, GLASS, 18.0, &[GlassStone]);
    light::decor(rig.out, level, ROSE, 10.0, &[RoseStoneA, RoseStoneB, RoseStoneC]);
    // 창을 지키는 석상 둘과, 들어서는 문간의 부러진 기둥
    for (shape, x, y, z, turn) in [(HoodedStatue, 163.4, rose::TOPS[2] + 1.4, -11.7, -FRAC_PI_2), (HoodedStatue, 163.4, rose::TOPS[2] + 1.4, 11.7, -FRAC_PI_2), (BrokenColumn, 2.4, 0.0, 4.4, 0.3), (KnightBust, 1.3, 0.0, -2.2, FRAC_PI_2)] {
        crate::dressing::heart::put(rig.out, shape, at(ROSE, x, y, z), Quat::from_rotation_y(turn), 1.5);
    }
    light::decor(rig.out, level, UNDER, 17.0, &[UnderStoneA, UnderStoneB, UnderStoneC]);
    light::decor(rig.out, level, RAIN, 12.0, &[RainStoneA, RainStoneB, RainStoneC, RainStoneD, RainStoneE]);
    // 앞마당의 연못과, 그 가운데에 잠긴 기둥 밑동
    for (n, x) in yard::PONDS.into_iter().enumerate() {
        yard_pond(rig.out, x, n);
    }
    falls::decor(rig.out);
    let rim = |i: u32| {
        let (sin, cos) = (i as f32 * TAU / 16.0).sin_cos();
        at(FALLS, 6.5 + cos * 4.55, 0.0, 71.0 + sin * 5.55)
    };
    (0..16).for_each(|i| kerbs(&mut rig, rim(i), rim(i + 1)));
    // 새싹이 있는 동북쪽은 비운다.
    for i in 0..6 {
        let (sin, cos) = (i as f32 * TAU / 7.0).sin_cos();
        piece(&mut rig, LilyPads, at(FALLS, 6.5 + cos * 2.9, 0.05, 71.0 + sin * 3.8), Quat::from_rotation_y(i as f32 * 2.1), Vec3::splat(1.0 + random(i + 8) * 0.35), Vec3::ONE);
    }
    for (n, (z, y)) in [(-76.6, 30.0), (17.4, 16.0), (75.0, 0.0)].into_iter().enumerate() {
        for x in [1.2, 26.8] {
            if n == 0 || x > 20.0 {
                gems(&mut rig, at(FALLS, x, y, z), 1.3, n as u32 + x as u32);
            }
        }
    }
    // 커튼 회랑: 위층의 긴 창에 드리운 비단
    let long = |room: usize| SPANS[room][1] - SPANS[room][0];
    // 창은 벽기둥의 간격에 맞추고, 비단은 한 칸 걸러 건다.
    let [first, step] = gothic::grid(long(CURTAIN), 7.0);
    for i in (0..((long(CURTAIN) - 2.0) / step).round() as usize).step_by(2) {
        let x = first + (i as f32 + 0.5) * step;
        // 문과 거친 벽과 높은 화단은 비켜 간다.
        if (130.0..140.0).contains(&x) || (58.0..72.0).contains(&x) || x < 12.0 {
            continue;
        }
        window(&mut rig, at(CURTAIN, x, 20.0, back(CURTAIN)), [3.2, 7.0], PANES[i % 3]);
        let (top, tall) = (25.1, 9.3);
        piece(&mut rig, CurtainRod, at(CURTAIN, x, top, back(CURTAIN) - 0.06), Quat::IDENTITY, Vec3::new(0.66, 1.0, 2.0), Vec3::ONE);
        for side in [1.0, -1.0] {
            // 오른쪽 폭은 왼쪽을 뒤집은 것이다.
            piece(&mut rig, Drape, at(CURTAIN, x - side * 2.1, top - tall / 2.0, back(CURTAIN) + 0.22), Quat::IDENTITY, Vec3::new(side * 0.75, tall / 7.0, 1.0), hex(VELVET[i / 2 % 3]) * 3.4);
            piece(&mut rig, Tassel, at(CURTAIN, x - side * 2.3, top - tall * 0.72, back(CURTAIN) + 0.2), Quat::IDENTITY, Vec3::new(side, 1.0, 1.0), Vec3::ONE);
        }
    }

    // 매달린 위층의 난간
    for z in [-4.9, 4.9] {
        for [west, east] in [[0.0, 20.0], [30.0, 58.0]] {
            rig.part(Box, at(CURTAIN, (west + east) / 2.0, 12.55, z).to_array(), [east - west, 0.12, 0.16], IRON);
            for i in 0..((east - west) / 2.0) as u32 {
                rig.part(Box, at(CURTAIN, west + 1.0 + i as f32 * 2.0, 12.25, z).to_array(), [0.12, 0.5, 0.12], STONES);
            }
        }
    }

    vaults(rig.out);

    // 복도마다 기둥에서 바깥벽으로 걸쳐 있던 홍예. 저마다 높이가 다르다.
    for (n, x) in [18.0, 56.0, 76.0, 93.0].into_iter().enumerate() {
        for side in [-1.0f32, 1.0] {
            let tall = 0.86 + 0.3 * random(n as u32 * 2 + (side > 0.0) as u32);
            let turn = Quat::from_rotation_y(-side * FRAC_PI_2);
            rig.out.push(instance(CurtainArch, at(CURTAIN, x, 0.0, side * 9.75), turn, Vec3::new(1.0, tall, 1.0 + 0.2 * (n % 2) as f32), (hex(THEME.trim) * 2.1).extend(1.0), BRICK));
        }
    }
    // 첫 문이 선 벽과 갱 앞의 벽. 기둥과 막힌 창으로 나누고, 갱의 안쪽에는 오를 벽이 보이게 창과 등을 단다.
    let west = Quat::from_rotation_y(-FRAC_PI_2);
    for side in [-1.0f32, 1.0] {
        for z in [3.6, 9.6] {
            gothic::pillar(rig.out, at(CURTAIN, 40.48, 0.0, side * z), west, 9.4, true, STONES);
        }
        window(&mut Rig::new(rig.out, at(CURTAIN, 40.44, 5.4, side * 6.6), west), Vec3::ZERO, [2.0, 4.4], PANES[1]);
    }
    for (n, (x, y, tall)) in [(134.5, 7.4, 4.6), (134.5, 16.4, 5.0), (142.0, 9.0, 6.0), (147.0, 9.0, 6.0), (142.0, 19.5, 6.0), (147.0, 19.5, 6.0)].into_iter().enumerate() {
        window(&mut rig, at(CURTAIN, x, y, -4.94), [if n < 2 { 1.7 } else { 2.4 }, tall], PANES[n % 3]);
    }
    for (x, y) in [(132.7, 3.6), (136.4, 3.6), (132.7, 11.6), (136.4, 11.6), (132.7, 20.4), (136.4, 20.4), (139.4, 6.0), (144.5, 6.0), (144.5, 15.0)] {
        gothic::lamp(rig.out, at(CURTAIN, x, y, -4.95), Quat::IDENTITY, 0.0, gothic::style(Place::Crystal).lamp);
    }

    // 네 유리 갱: 구석의 수정
    for (n, x) in [1.4, 54.6, 1.4, 54.6].into_iter().enumerate() {
        gems(&mut rig, at(GLASS, x, 0.0, if n < 2 { -3.6 } else { 0.4 }), 1.0 + random(n as u32) * 0.8, n as u32);
    }
    // 단마다 유리를 지켜보는 석상과, 바닥에 쓰러져 남은 기둥
    for (shape, x, y, turn) in [(HoodedStatue, 19.0, glass::LEDGE, 0.5), (HoodedStatue, 37.0, glass::LEDGE, -0.5), (BrokenColumn, 33.4, 0.0, 0.3), (KnightBust, 30.2, 36.0, -0.2), (KnightBust, 25.8, 36.0, 0.2)] {
        crate::dressing::heart::put(rig.out, shape, at(GLASS, x, y, -4.0), Quat::from_rotation_y(turn), 1.4);
    }
    moon::decor(rig.out);

    rain::decor(rig.out);
    well::decor(rig.out);

    // 기둥마다 서쪽 벽의 등과 머리의 촛대가 다음에 오를 데를 비춘다.
    let lamp = hex(gothic::style(Place::Crystal).lamp);
    for (top, radius) in rose::DRUMS.into_iter().chain([rose::HEAD, rose::TOWER]) {
        for (k, a) in [150.0f32, 180.0, 210.0].into_iter().enumerate() {
            let turn = Quat::from_rotation_y((a + 90.0).to_radians());
            let side = Quat::from_rotation_y(a.to_radians()) * Vec3::X;
            gothic::lamp(rig.out, at(ROSE, top.x, top.y - if k == 1 { 6.6 } else { 4.4 }, top.z) + side * (radius - 1.4), turn, 0.0, gothic::style(Place::Crystal).lamp);
        }
        for a in [75.0f32, 285.0] {
            gothic::candelabrum(rig.out, at(ROSE, top.x, top.y, top.z) + Quat::from_rotation_y(a.to_radians()) * Vec3::X * (radius - 0.8), Quat::IDENTITY, lamp);
        }
    }
    // 장미 다리: 다리 양옆으로 솟은 검붉은 장미와 가시덩굴
    for i in 0..10 {
        let x = 14.0 + i as f32 * 9.6;
        // 뒤에서 따라가는 화면을 가리지 않게 작고 높다.
        let high = 15.0 + x.min(56.0) * 0.32;
        bloom(&mut rig, at(ROSE, x, high + random(i as u32 + 30) * 4.0, -11.8), -1.1, 1.4 + random(i as u32) * 0.8, high + 6.0, [0x742438, 0x5e3a58, 0x5c1c34][i % 3]);
        if (62.0..98.0).contains(&(x + 4.0)) {
            bloom(&mut rig, at(ROSE, x + 4.0, 16.5 + random(i as u32 + 60) * 1.5, 9.5), -1.9, 1.1 + random(i as u32) * 0.6, 22.0, [0x5e3a58, 0x742438][i % 2]);
        }
    }
    // 긴 길이 끝나는 벽마다 장미창을 하나씩 건다. 장미 다리의 창은 눈이 깨우는 빛이 앞에서 번지게 벽 뒤로 물린다.
    ballroom::rose(rig.out, at(ROSE, long(ROSE) + 1.0, rose::WINDOW.y, 0.0), Quat::from_rotation_y(-FRAC_PI_2), GREAT);
    ballroom::rose(rig.out, at(CURTAIN, -0.98, 19.5, 0.0), Quat::from_rotation_y(FRAC_PI_2), 6.0);
    // 창이 없는 동쪽 갱의 벽 밑
    for (x, z) in [(133.0, -4.4), (142.0, -4.4), (3.0, -11.8), (39.2, -12.4), (39.2, 12.2), (54.6, -12.4), (54.6, 12.4), (93.4, -12.6), (93.4, 12.6), (129.4, -9.0), (129.4, 9.0)] {
        gothic::candelabrum(rig.out, at(CURTAIN, x, 0.0, z), Quat::IDENTITY, hex(gothic::style(Place::Crystal).lamp));
    }
    whale::decor(rig.out);
    ballroom::decor(rig.out);
}

/// 장미 다리의 꽃잎이면 그리고 참을 돌려준다. 물 위에 오므려 있다가 발판을 밟으면 솟으며 벌어지고, 질 때가 되면 떨며 잎맥의 불이 꺼져 간다.
pub fn petal(rig: &mut Rig, world: &sim::World, block: usize, group: usize) -> bool {
    let b = &world.level.blocks[block];
    let on = world.level.floor.as_ref().is_some_and(|f| f.place == Place::Crystal) && (rose::PETALS..rose::PETALS + rose::RUN).contains(&group) && (SPANS[ROSE][0]..SPANS[ROSE][1]).contains(&b.center.x);
    if !on {
        return false;
    }
    let (time, seed) = (world.tick as f32 * sim::DT, group as u32 * 40);
    let bloom = world.level.gates.iter().find(|g| g.block == block).map_or(0.0, |g| g.t);
    let left = world.level.switches.iter().find(|s| s.group == group).map_or(0, |s| s.on_until.saturating_sub(world.tick));
    let fading = left > 0 && left < 80;
    // 다 피어 딛을 수 있을 때는 규칙의 상자와 꼭 맞는다.
    let open = bloom * bloom * (3.0 - 2.0 * bloom);
    let shiver = if fading { (time * 41.0).sin() * 0.006 } else { 0.0 };
    let turn = Quat::from_rotation_x((1.0 - open) * 0.9 + shiver) * Quat::from_rotation_z((1.0 - open) * 0.5);
    let size = Vec3::new(0.45 + 0.55 * open, 1.0, 0.35 + 0.65 * open);
    rig.lucent(RosePetal, Vec3::ZERO, turn, size, Vec3::splat(0.55 + 0.45 * open));
    let color = crate::models::group_color(group);
    let heat = if fading { 0.45 + 0.45 * (time * 14.0).sin().abs() } else { 0.35 + 0.5 * open };
    devices::inlay(rig, RosePetalVein, Vec3::ZERO, turn, size, color, heat);
    let at = rig.at;
    for k in 0..if fading || (0.02..0.98).contains(&bloom) { 12 } else { 3 } {
        // 떨어져 날리는 잔꽃잎
        let p = (time * 0.4 + random(seed + k)).fract();
        let spot = at + Vec3::new((random(seed + k + 50) - 0.5) * 7.0 + p, 0.3 - 3.5 * p * p, (random(seed + k + 90) - 0.5) * 6.0);
        let spin = Quat::from_rotation_y(time * 2.0 + k as f32) * Quat::from_rotation_x(time * 3.0 + k as f32 * 2.0);
        rig.out.push(instance(Petal, spot, spin, Vec3::new(0.22, 0.32, 0.12) * (p * PI).sin(), hex(0x8a2c44).extend(1.0), PLAIN));
    }
    devices::motes(rig.out, at + Vec3::Y * 0.4, 2.4, color, time, seed, if fading { 9 } else { 3 });
    true
}

/// 얼어붙은 커튼의 자락. 위에는 고드름이 주름지고 밑에는 수정이 돋아, 평평한 판으로 보이지 않는다. 깨지면 함께 사라진다.
pub fn curtain_ice(out: &mut Vec<Instance>, world: &sim::World, room: usize) {
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    let [west, east] = SPANS[room];
    let near = |b: &sim::level::Block| world.players.iter().flatten().any(|p| (p.pos.x - b.center.x).abs() < 40.0);
    for b in world.level.blocks.iter().filter(|b| b.look == sim::level::Look::Crystal && (west..east).contains(&b.center.x) && b.half.y > 0.0 && near(b)) {
        let (top, foot) = (b.center.y + b.half.y, if room == CURTAIN { (b.center.y - b.half.y).max(0.0) } else { b.center.y - b.half.y + 0.2 });
        // 넓은 쪽을 따라 늘어놓는다.
        let (wide, along, face) = if b.half.x > b.half.z { (b.half.x, b.rot * Vec3::X, b.rot * Vec3::Z) } else { (b.half.z, b.rot * Vec3::Z, b.rot * Vec3::X) };
        let heading = f32::atan2(face.x, face.z);
        let count = (wide / 1.1).round() as u32;
        for k in 0..count * 2 {
            let (side, n) = (if k % 2 == 0 { -1.0 } else { 1.0 }, k / 2);
            let seed = k + b.center.x.abs() as u32;
            let spot = |out: f32, y: f32| b.center.with_y(y) + along * ((n as f32 + 0.5) / count as f32 * 2.0 - 1.0 + (random(seed) - 0.5) * 0.12) * wide + face * side * out;
            let turn = Quat::from_rotation_y(heading + if side > 0.0 { 0.0 } else { PI } + (random(seed + 3) - 0.5) * 0.5);
            // 주름은 위가 굵고 저마다 다른 데까지 흘러내린다.
            let long = (top - foot) * (0.35 + 0.5 * random(seed + 5));
            rig.out.push(Instance { form: LUCENT, ..instance(IceCrest, spot(0.42, top), turn, Vec3::new(1.5, long / 0.73, 0.9), hex(0xa8d4e4).extend(1.0), PLAIN) });
            if random(seed + 7) < 0.6 {
                piece(&mut rig, Geode, spot(0.75, foot), turn, Vec3::splat(0.6 + 0.8 * random(seed + 9)), hex(0x8fd0ee));
                rig.out.last_mut().expect("방금 넣었다").form = LUCENT;
            }
        }
        // 옆 폭이 깨져 드러난 마구리도 겹겹이 흘러내린 얼음이 감싼다.
        for side in [-1.0f32, 1.0] {
            let end = b.center + along * side * (wide + 0.1);
            if world.level.blocks.iter().any(|o| o.look == sim::level::Look::Crystal && o.half.y > 0.0 && (o.rot.inverse() * (end - o.center)).abs().cmple(o.half).all()) {
                continue;
            }
            let count = ((top - foot) / 0.9).ceil();
            let turn = |seed: u32| Quat::from_rotation_y(f32::atan2(along.x * side, along.z * side) + (random(seed) - 0.5) * 0.5);
            for k in 0..count as u32 {
                let seed = k * 3 + (b.center.z + side * 50.0).abs() as u32;
                let high = foot + (k as f32 + 0.6 + 0.4 * random(seed + 6)) / count * (top - foot);
                let spot = b.center.with_y(high) + along * side * (wide - 0.40 + 0.30 * random(seed + 1));
                // 모서리를 넘겨 감싸고, 위아래로 겹쳐 평평한 면이 비치지 않는다.
                let size = Vec3::new(0.56 + 0.12 * random(seed + 3), 4.5 + 4.0 * random(seed + 2), 0.9);
                rig.out.push(Instance { form: LUCENT, ..instance(IceCrest, spot, turn(seed + 5), size, hex(0xa8d4e4).extend(1.0), PLAIN) });
            }
            piece(&mut rig, Geode, b.center.with_y(foot) + along * side * (wide + 0.1), turn(2), Vec3::splat(1.0), hex(0x8fd0ee));
            rig.out.last_mut().expect("방금 넣었다").form = LUCENT;
        }
    }
}

/// 갈라진 바닥 밑을 흐르는 물.
pub fn curtain_water(out: &mut Vec<Instance>) {
    let [a, b] = curtain::TORN.map(|[west, east]| [(west + east) / 2.0, east - west, 9.0]);
    for [x, wide, long] in [[47.0, 13.0, 28.0], [84.5, 9.0, 28.0], [100.0, 8.0, 28.0], a, b] {
        falls::stream(out, at(CURTAIN, x, curtain::DEEP + 8.0, 0.0), Quat::from_rotation_x(-FRAC_PI_2), [wide, long], 0.05, 6);
    }
}

/// 유리를 뚫고 지나는 빛의 자리와, 갱 바깥의 벽을 타고 새는 물.
pub fn glass_light(out: &mut Vec<Instance>, world: &sim::World, time: f32) {
    let pane = at(GLASS, 28.0, 0.0, 0.0).x;
    for (n, lamp) in sim::crystal::light::of(world, GLASS).1.iter().enumerate().filter(|(_, l)| l.lit && l.ice.is_none()) {
        let (from, to) = (lamp.glass(), lamp.end);
        let part = (pane - from.x) / (to.x - from.x);
        let hit = from.lerp(to, part);
        if (0.0..1.0).contains(&part) && hit.y > 3.0 {
            // 물결처럼 퍼지는 무늬가 막히지 않고 지나감을 알린다.
            let run = (time * 0.7 + n as f32 * 0.3).fract();
            fx::sprite(out, hit, 1.6, (light::MOONLIGHT, 0.7), (1, 0.0, 0.0));
            fx::sprite(out, hit, 0.8 + run * 2.6, (hex(light::SIGHT), 0.7 * (1.0 - run)), (3, 0.0, 0.0));
        }
    }
    // 바닥 밑 납골당의 창살 뒤에서 가물거리는 불빛
    for (n, x) in [3.5, 17.5, 31.5, 45.5].into_iter().enumerate() {
        let flame = 0.75 + 0.25 * (time * (5.0 + n as f32) + n as f32 * 2.0).sin() * (time * 3.1 + n as f32).cos();
        fx::sprite(out, at(GLASS, x, -7.8, 3.3), 4.6, (hex(0xd07a34), 0.5 * flame), (0, 0.0, 0.0));
    }
    for x in [4.4, 51.6] {
        falls::sheet(out, at(GLASS, x, 38.0, -4.75), Quat::IDENTITY, [1.5, 38.0], 0.55, x as u32);
        falls::stream(out, at(GLASS, x, 0.06, -3.6), Quat::from_rotation_x(-FRAC_PI_2), [3.4, 2.6], 0.05, 6);
    }
}

/// 기둥들이 잠긴 물과, 가운데의 눈이 뜨면 색유리를 지나 쏟아지는 빛.
pub fn rose_light(out: &mut Vec<Instance>, world: &sim::World, time: f32) {
    falls::stream(out, at(ROSE, 83.0, -9.0, 0.0), Quat::from_rotation_x(-FRAC_PI_2), [166.0, 26.0], 0.05, 6);
    if !world.level.group_on(rose::EYE, world.tick) {
        return;
    }
    let breath = 0.9 + 0.1 * (time * 1.3).sin();
    let face = at(ROSE, 165.6, rose::WINDOW.y, 0.0);
    // 깨어난 색유리. 어두운 유리 바로 앞에 겹친다.
    let glass = instance(RoseGlass, at(ROSE, 166.9, rose::WINDOW.y, 0.0), Quat::from_rotation_y(-FRAC_PI_2), Vec3::new(GREAT / 2.34, GREAT / 2.34, 16.0), (ROSE_GLASS * 3.6 * breath + 0.02).extend(1.0), GLOW);
    out.push(glass);
    fx::sprite(out, face, 33.0, (hex(0x5fb4ff), 0.42 * breath), (0, 0.0, 0.0));
    for i in 0..9 {
        let turn = Quat::from_rotation_x(i as f32 * TAU / 9.0 + 0.2);
        let from = face + turn * Vec3::Y * 8.0;
        // 꽃잎마다 다른 색의 줄기가 단 위로 비스듬히 내린다.
        let to = at(ROSE, 146.0 + random(i) * 8.0, rose::TOPS[2], (from.z - face.z) * 1.5);
        fx::beam(out, from, to, 1.2, fx::Style::Tint(hex([0x4fa8ff, 0x46d6c8, 0x9a86ff][i as usize % 3])), 0.16 * breath);
    }
}

/// 연못의 물.
pub fn yard_water(out: &mut Vec<Instance>) {
    let [west, east] = yard::MOAT;
    falls::stream(out, at(YARD, (west + east) / 2.0, yard::DEEP + 0.3, 0.6), Quat::from_rotation_x(-FRAC_PI_2), [east - west, 18.6], 0.05, 6);
    for x in yard::PONDS {
        falls::stream(out, at(YARD, x, yard::DEEP + 0.3, 14.6), Quat::from_rotation_x(-FRAC_PI_2), [11.0, 9.4], 0.05, 6);
    }
}

/// 연못에 잠긴 석상 하나와 수련.
fn yard_pond(out: &mut Vec<Instance>, x: f32, n: usize) {
    let mut rig = Rig::new(out, at(YARD, x, yard::DEEP, 0.0), Quat::IDENTITY);
    crate::dressing::heart::put(rig.out, [HoodedStatue, BrokenColumn, KnightBust][n], rig.at + Vec3::Z * 17.0, Quat::from_rotation_y(if n == 1 { 0.4 } else { PI }), 1.5);
    for i in 0..5 {
        let a = 0.35 + i as f32 * 0.62;
        piece(&mut rig, LilyPads, Vec3::new(a.cos() * 3.1, 0.33, 18.4 - a.sin() * 2.9), Quat::from_rotation_y(i as f32 * 2.1), Vec3::splat(0.9 + random(i + n as u32 * 9) * 0.4), Vec3::ONE);
    }
}

/// 떠다니는 빛가루.
pub fn alive(out: &mut Vec<Instance>, time: f32) {
    // 방마다 먼지처럼 드문드문. 끝이 -3.6인 방은 옆에서 보아 길이 좁다.
    for (room, [west, east]) in SPANS.into_iter().enumerate() {
        let (high, low, count) = match room {
            FALLS => (44.0, -40.0, 30),
            GLASS | UNDER => (44.0, -3.6, 30),
            CURTAIN => (24.0, -3.6, 40),
            ROSE => (32.0, -5.0, 45),
            // 빗줄기는 사람의 둘레에만 그린다(`rain::scene`).
            RAIN => continue,
            _ => (13.0, -6.0, 40),
        };
        let x = |far: f32| west + (east - west) * far;
        for i in 0..count {
            let seed = i + room as u32 * 400;
            let rise = (time * (0.03 + random(seed) * 0.04) + random(seed + 100)).fract();
            let z = if room == FALLS { low + random(seed + 200) * -2.0 * low } else { low + random(seed + 200) * 4.0 };
            let at = Vec3::new(x((i as f32 + 0.5) / count as f32) + (time * 0.6 + i as f32).sin() * 0.8, rise * high, z);
            let size = (rise * PI).sin() * (0.07 + random(seed + 300) * 0.09);
            fx::sprite(out, at, size * 2.4, (hex(GEMS[i as usize % 2 * 3]), 0.9), (1, random(seed + 500), 0.0));
        }
    }
}

/// `at`을 가운데로 키우거나 줄인다.
fn scale(out: &mut [Instance], at: Vec3, size: f32) {
    let squeeze = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(size.max(0.01))) * Mat4::from_translation(-at);
    out.iter_mut().for_each(|part| part.model = squeeze * part.model);
}

/// 보스가 만든 물건.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32, middle: f32) {
    let start = out.len();
    let ticks = p.ticks as f32;
    // 솟아나고, 저절로 사라지기 전에 줄어든다.
    let grown = (ticks / 14.0).min(1.0) * ((p.life as f32 - ticks) / 20.0).min(1.0);
    match p.kind {
        PropKind::Pillar if p.flung.is_some() => {
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::IDENTITY) };
            for i in 0..8 {
                let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0 + time * 9.0) * Quat::from_rotation_z(i as f32 * 1.3);
                rig.turned(if i % 2 == 0 { GoldSplinter } else { Splinter }, turn * Vec3::X * 0.75, turn, Vec3::new(0.4, 1.0, 0.4), Vec3::splat(1.3));
            }
            fx::sprite(out, at, 4.0, (hex(golem::GOLD), 0.9), (0, 0.0, 0.0));
        }
        PropKind::Pillar => {
            // 방울에 맞을수록 낮아진다.
            let tall = 0.6 + p.hp * 0.08;
            let foot = at - Vec3::Y * p.size;
            let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, foot, Quat::from_rotation_y(p.pos.x)) };
            rig.turned(Splinter, Vec3::Y * 1.25 * tall, Quat::IDENTITY, Vec3::new(1.25, 3.3 * tall, 1.25), Vec3::ONE);
            for i in 0..6 {
                let lean = Quat::from_rotation_y(i as f32 * TAU / 6.0) * Quat::from_rotation_x(0.42);
                let long = (1.5 + random(i + 7) * 0.8) * tall;
                rig.turned(Splinter, lean * Vec3::Y * long * 0.45 + lean * Vec3::Z * 0.25, lean, Vec3::new(0.66, long * 1.1, 0.66), Vec3::splat(0.8 + random(i) * 0.4));
            }
            if p.down > 0 {
                // 광선을 받아 빛이 차오른다. 다 차면 깨져 날아간다.
                let mut rig = Rig { material: GLOW, ..Rig::new(out, foot, Quat::IDENTITY) };
                rig.turned(GoldSplinter, Vec3::Y * 1.25 * tall, Quat::from_rotation_y(time * 6.0), Vec3::new(1.3, 3.45 * tall, 1.3), Vec3::splat(0.8 + p.down as f32 * 0.05));
            }
            scale(&mut out[start..], foot, grown);
        }
        PropKind::Mirror => {
            let foot = at.with_y(0.0);
            let stopped = p.down > 0;
            // 멈추면 고개를 숙이고, 다시 켜질 때가 가까우면 떨린다.
            let shake = if (1..60).contains(&p.down) { (time * 30.0).sin() * 0.05 } else { 0.0 };
            let lean = Quat::from_rotation_y(if p.pos.x > middle { -0.45 } else { 0.45 }) * Quat::from_rotation_z(shake) * Quat::from_rotation_x(if stopped { 0.35 } else { 0.0 });
            let mut rig = Rig::new(out, foot, lean);
            // 켜져 있으면 놋쇠 틀이 스스로 빛나고, 발치의 고리는 보스를 도는 고리와 같은 빛깔이다.
            rig.material = if stopped { PLAIN } else { GLOW };
            let gold = hex(if stopped { 0x8f86a0 } else { 0xfff0d0 }) * if stopped { 1.0 } else { 1.3 };
            piece(&mut rig, LookingFoot, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.2), gold);
            piece(&mut rig, LookingFrame, Vec3::Y * 1.72, Quat::IDENTITY, Vec3::splat(0.85), gold);
            rig.turned(Ball, Vec3::Y * 1.72, Quat::IDENTITY, Vec3::new(1.7, 2.32, 0.3), hex(0x4a4462));
            rig.material = GLOW;
            // 빛은 맞을수록 줄고, 멈춘 뒤에는 아래부터 다시 차오른다.
            let full = if stopped { 1.0 - (p.down as f32 / MIRROR_STOP as f32).min(1.0) } else { 0.4 + p.hp * 0.12 };
            rig.turned(Ball, Vec3::new(0.0, 0.56 + 1.16 * full, 0.06), Quat::IDENTITY, Vec3::new(1.6, 2.2, 0.32) * full.max(0.01), hex(if stopped { 0x8a93c8 } else { 0xf4ecff }));
            if !stopped {
                rig.turned(Shard, Vec3::new(-0.25, 2.0, 0.2), Quat::from_rotation_z(-0.5), Vec3::new(0.06, 0.5, 0.03), hex(0xb79bff));
                rig.turned(Ring, Vec3::Y * 0.08, Quat::IDENTITY, Vec3::new(3.2, 0.7, 3.2), hex(0xcdb8ff));
            }
            scale(&mut out[start..], foot, grown);
        }
        PropKind::Bud => {
            let near = (ticks / BITE as f32).min(1.0);
            let held = p.holds.is_some();
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at - Vec3::Y * 0.5, Quat::IDENTITY) };
            if !held {
                // 물리는 자리. 안쪽이 다 차면 다문다.
                let wide = (p.size + 0.5) * 2.0;
                fx::mark(rig.out, at - Vec3::Y * 0.5, wide, near);
            }
            // 바닥에 누워 있던 결정들이 때가 되면 일어서서 몸을 가둔다.
            rig.material = CRYSTAL;
            let shut = if held { 1.0 } else { ((ticks - BITE as f32 + 6.0) / 8.0).clamp(0.0, 1.0) };
            for i in 0..7 {
                let around = Quat::from_rotation_y(i as f32 * TAU / 7.0);
                let spike = around * Quat::from_rotation_x(1.35 - shut * 1.62);
                let long = (1.2 + random(i) * 0.35) * (0.35 + near * 0.65);
                rig.turned(Splinter, around * Vec3::Z * (0.35 + shut * 0.45) + Vec3::Y * 0.1 + spike * Vec3::Y * long * 0.45, spike, Vec3::new(0.42, long, 0.42), Vec3::ONE);
                let stub = around * Quat::from_rotation_y(0.45) * Quat::from_rotation_x(1.1 - shut * 0.7);
                rig.turned(GoldSplinter, stub * Vec3::Y * 0.35 + Vec3::Y * 0.05, stub, Vec3::new(0.16, 0.6 * near, 0.16), Vec3::ONE);
            }
        }
        _ => {}
    }
}

/// 바닥에서 솟는 수정 창. 솟기 전에는 맞을 자리가 차오른다.
pub fn spear(out: &mut Vec<Instance>, h: &Hazard, at: Vec3) {
    let near = (h.ticks as f32 / h.wait as f32).min(1.0);
    // 바닥에 깔린 연잎과 꽃무늬에 잠기지 않게 조금 띄운다.
    fx::mark(out, at + Vec3::Y * 0.05, h.size * 2.4, near);
    if h.ticks >= h.wait {
        // 솟았다가 사라지기 직전에 가라앉는다.
        let up = ((h.ticks - h.wait) as f32 / 4.0).min((h.life - h.ticks) as f32 / 5.0).clamp(0.05, 1.0);
        let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, at, Quat::from_rotation_y(at.x * 3.0)) };
        rig.turned(Splinter, Vec3::Y * h.way.y * up * 0.45, Quat::IDENTITY, Vec3::new(h.size * 1.5, h.way.y * 1.3 * up, h.size * 1.5), Vec3::ONE);
        for i in 0..4 {
            let lean = Quat::from_rotation_y(i as f32 * FRAC_PI_2) * Quat::from_rotation_x(0.3);
            let long = h.way.y * 0.65 * up;
            rig.turned(if i == 3 { GoldSplinter } else { Splinter }, lean * Vec3::Y * long * 0.4 + lean * Vec3::Z * h.size * 0.3, lean, Vec3::new(h.size * 0.8, long, h.size * 0.8), Vec3::splat(0.75));
        }
        let (age, seed) = ((h.ticks - h.wait) as f32, (at.x * 7.0 + at.z * 3.0) as i32 as u32);
        golem::burst(out, at, age, 7, seed);
        fx::burst(out, at + Vec3::Y * 0.05, 2.2, 0xb8c4d0, (seed, age / 40.0));
        fx::sprite(out, at + Vec3::Y * 0.3, 2.6, (hex(golem::GOLD), 0.5 * up), (0, 0.0, 0.0));
    }
}

/// 켜진 광선을 감아 도는 조각. 빛은 `fx::hazard`가 그린다.
pub fn ray(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, time: f32) {
    if h.ticks < h.wait {
        return;
    }
    let way = h.way.normalize_or(Vec3::X);
    let mut rig = Rig { material: CRYSTAL, ..Rig::new(out, at, Quat::from_rotation_arc(Vec3::X, way)) };
    let long = (h.way * h.reach).length();
    for i in 0..(long / 1.6) as u32 {
        let x = (i as f32 * 1.6 + time * 9.0) % long;
        let turn = Quat::from_rotation_x(x * 1.7 - time * 8.0);
        let size = h.size * (0.35 + random(i) * 0.35);
        rig.turned(if i % 3 == 0 { GoldSplinter } else { Splinter }, Vec3::X * x + turn * Vec3::Y * h.size * 1.05, turn * Quat::from_rotation_z(-1.2), Vec3::new(size, size * 2.6, size), Vec3::ONE);
    }
}

/// 골렘의 동작을 미리 알리는 바닥의 표시.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3, time: f32) {
    if b.dazed > 0 {
        return;
    }
    if let Some((from, vel, half, near)) = sweep(b) {
        // 물결이 나갈 줄과 가는 쪽. 줄의 폭은 물결이 맞는 폭과 같다.
        fx::lane(out, from - vel.normalize_or(Vec3::X) * RING_WIDTH, vel, (RING_WIDTH * 2.0, half.length()), (hex(fx::DANGER), 0.9), near);
        for i in 0..5 {
            // 나갈 쪽으로 미끄러지는 짧은 바람
            let side = half.normalize_or(Vec3::Z) * (i as f32 - 2.0) * half.length() * 0.4;
            let go = vel.normalize_or(Vec3::X) * (1.2 + (time * 1.6 + i as f32 * 0.3).fract() * 2.2);
            fx::trail(out, from + side + go + Vec3::Y * 0.35, vel, (0.3, 1.8), (hex(golem::GOLD), 0.9), i * 40);
        }
    }
    // 휘는 파편을 뿌리기 전에 발밑에서 조각이 모인다. 겹쳐서 할 때는 몸짓으로 알 수 없다.
    let petals = b.over.iter().find(|l| l.act == act::PETALS && l.level == 1).map(|l| l.ticks).or((b.act == act::PETALS && b.level == 1).then_some(b.ticks));
    if let Some(near) = petals.filter(|t| *t < 50).map(|t| t as f32 / 50.0) {
        let mut rig = Rig { material: GLOW, ..Rig::new(out, at.with_y(ground(b) + 0.9), Quat::IDENTITY) };
        for i in 0..8 {
            let turn = Quat::from_rotation_y(i as f32 * TAU / 8.0 + time * 5.0);
            rig.turned(if i % 2 == 0 { GoldSplinter } else { Splinter }, turn * Vec3::X * (2.6 - near * 1.4), turn * Quat::from_rotation_z(1.2), Vec3::new(0.3, 0.7, 0.3) * (0.5 + near * 0.5), Vec3::ONE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 표가 모형의 본래 크기와 다르면 창에서 커튼이, 사자의 입에서 물이 어긋난다.
    #[test]
    fn the_table_holds_the_real_size_of_every_piece() {
        let file = gltf::Gltf::from_slice(crate::shapes::CONSERVATORY_GLB).unwrap();
        let parts = crate::shapes::CONSERVATORY.iter().chain(&crate::shapes::TURF);
        assert_eq!(parts.clone().count(), file.nodes().count());
        for (shape, name) in parts {
            let node = file.nodes().find(|n| n.name() == Some(name)).unwrap();
            let size = Vec3::from(node.transform().decomposed().2);
            assert!((reach(*shape) - size).abs().max_element() < 0.0015, "{name} {size}");
            let far = node.mesh().unwrap().primitives().map(|p| Vec3::from(p.bounding_box().max).max(-Vec3::from(p.bounding_box().min))).fold(Vec3::ZERO, Vec3::max);
            assert!(far.cmplt(Vec3::splat(1.001)).all() && far.x > 0.999, "{name} {far}");
        }
    }
}
