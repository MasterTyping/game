//! 바람의 정원과 안뜰, 모리의 상점, 보스 팔랑.

mod wall;
mod yard;

use glam::{Quat, Vec3};
use sim::boss::{Boss, Hazard, Prop, PropKind, TWISTER_HEIGHT};
use sim::garden::{BLOW, FAN_GAP, LANE_HALF, SPANS, aimed, fan, lane, rushed};
use sim::arena::LEE;
use sim::castle::Place;
use sim::hub::MOUNDS;
use sim::level::{Level, Look};
use sim::{DT, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dressing::gothic;
use crate::models::{DARK, Rig, Theme, hex, random, theme};
use crate::fx::{self, Bulk, DANGER, Style};
use crate::render::{BRICK, GLAZED, GLOW, Instance, PLAIN, STONE};
use crate::rooms;
use crate::shapes::Shape::*;

pub mod hill;
mod maze;
pub mod meadow;
mod mill;
mod tree;

/// 제 색을 가진 잎에 곱하는, 볕에 바랜 정도.
const LEAVES: [u32; 3] = [0xffffff, 0xe4e8da, 0xf4f0d8];
const PETALS: [u32; 3] = [0xa8506a, 0xb8b4b8, 0xb08c40];

pub const THEME: Theme = Theme {
    floor: (STONE, 0xa4aaa8),
    wall: (STONE, 0x868c90),
    hedge: (STONE, 0x767c7c),
    trim: 0xb4b8ba,
    cloths: [0x7e5cb8, 0xb03e4c, 0x2c859e, 0x348a58, 0xc08e34],
    green: false,
};

/// 잎과 꽃을 따로 심는 미로의 자리인지.
pub(crate) fn maze(x: f32) -> bool {
    (SPANS[3][0] - 2.0..SPANS[3][0] + 172.0).contains(&x)
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    rooms::dress(out, level, &THEME);
    tree::decor(out, level, SPANS[1][0]);
    meadow::decor(out, level, SPANS[2][0]);
    maze::decor(out, level, SPANS[3][0]);
    mill::decor(out, level, SPANS[4][0]);
    yard::decor(out, level, SPANS[0][0]);
    wall::decor(out, level, SPANS[5][0]);
    hill::decor(out, level);
}

/// 단의 윗면에 덮는 판석. `top`은 윗면의 가운데, `wide`와 `deep`은 절반이다.
pub(crate) fn turf(rig: &mut Rig, top: Vec3, wide: f32, deep: f32) {
    rig.material = THEME.floor.0;
    rig.turned(Box, top - Vec3::Y * 0.1, Quat::IDENTITY, Vec3::new(wide * 2.0 + 0.1, 0.24, deep * 2.0 + 0.1), hex(THEME.floor.1));
}

/// 다가가면 켜지는 것의 모습. 번호는 `sim::garden`의 미로(60부터)와 풍차(80부터)의 것이다.
pub fn lock(out: &mut Vec<Instance>, group: usize, at: Vec3, on: bool, time: f32) {
    let spin = Quat::from_rotation_y(time * 1.6);
    match group {
        // 반쪽 열쇠. 미로의 것은 바닥 밑에 있으므로 새장 위로 올려 그린다.
        61 | 81 if !on => {
            let at = at.with_y(at.y.max(3.6) + (time * 2.0).sin() * 0.12);
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at, spin) };
            rig.turned(Key, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.5), Vec3::splat(1.6));
        }
        // 뜰의 등불. 위에서 보므로 지붕을 덮지 않는다.
        63..=66 => {
            let mut rig = Rig::new(out, at.with_y(0.0), Quat::IDENTITY);
            rig.part(YardLamp, [0.0; 3], [1.0; 3], WARM);
            if on {
                rig.material = GLOW;
                rig.part(Ring, [0.0, 0.1, 0.0], [2.6, 0.5, 2.6], 0xffd98a);
            }
            rig.part(Ball, [0.0, 2.8, 0.0], [1.3; 3], if on { 0xffd98a } else { 0x6f7a88 });
        }
        // 두 반쪽을 모으는 자리는 미로와 풍차의 끝이라, 거기에 이미 바람개비가 있다.
        9 => {}
        // 성벽의 벼랑에서는 불어야 하는 바람개비로 보이지 않게 그리지 않는다.
        109 => {}
        // 나머지는 다다르면 도는 바람개비. 미로와 풍차의 끝에서는 문을 가리지 않게 옆에 선다.
        _ => {
            let foot = if matches!(group, 60 | 80) { Vec3::new(at.x, 0.0, -3.5) } else { at - Vec3::Y };
            let mut rig = Rig::new(out, foot, Quat::IDENTITY);
            rig.part(Pole, [0.0; 3], [1.0, 0.66, 1.0], WARM);
            rig.turned(Pinwheel, Vec3::new(0.0, 2.7, 0.15), Quat::from_rotation_z(if on { time * 9.0 } else { 0.0 }), Vec3::splat(1.1), Vec3::ONE);
        }
    }
}

/// 모리의 상점. 홀 밑의 둥근 천장 지하실에 책장과 짐과 화로를 벽으로 붙여 놓는다.
pub fn shop(out: &mut Vec<Instance>) {
    let lamp = hex(gothic::style(Place::Shop).lamp);
    let (east, west) = (Quat::from_rotation_y(FRAC_PI_2), Quat::from_rotation_y(-FRAC_PI_2));
    let mut rig = Rig { material: BRICK, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    // 물건 뒤의 막힌 홍예와, 천장의 갈비뼈를 받치는 받침돌
    rig.turned(HallArcade, Vec3::new(12.0, 0.0, -7.0), Quat::IDENTITY, Vec3::new(1.15, 1.0, 1.0), Vec3::ONE);
    for x in [7.0, 13.0] {
        rig.turned(HallCorbel, Vec3::new(x, 6.0, -7.0), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    }
    rig.material = PLAIN;
    for (shape, at, turn, size) in [
        (Bookcase, Vec3::new(6.0, 0.0, -7.0), Quat::IDENTITY, 1.0),
        (Bookcase, Vec3::new(0.0, 0.0, 0.6), east, 1.0),
        (Barrels, Vec3::new(18.7, 0.0, -1.6), west, 1.0),
        (CrateStack, Vec3::new(19.95, 0.0, 1.2), west, 1.0),
        (Sacks, Vec3::new(18.6, 0.0, 2.9), west, 1.0),
        (Shelf, Vec3::new(18.4, 5.07, -6.6), Quat::IDENTITY, 1.0),
    ] {
        rig.turned(shape, at, turn, Vec3::splat(size), Vec3::ONE);
    }
    rig.turned(Suitcase, Vec3::new(6.2, 0.0, -4.6), Quat::from_rotation_y(0.5), Vec3::splat(1.4), hex(0x8a8078));
    // 깔개의 붉은 무늬를 식힌다.
    rig.turned(Rug, Vec3::new(11.0, 0.02, 1.0), Quat::IDENTITY, Vec3::new(5.1, 1.0, 3.2), hex(0x7f8aa6));
    // 지갑 깃발을 드리운 쇠막대
    for x in [10.6, 13.7] {
        rig.turned(Cylinder, Vec3::new(x, 6.9, -6.2), Quat::IDENTITY, Vec3::new(0.05, 4.2, 0.05), hex(0x14161a));
    }
    for x in [2.98, 10.0, 17.02] {
        let hook = Vec3::new(x, 9.5, -0.73);
        rig.turned(Chandelier, hook, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        gothic::flames(rig.out, Flames, hook, Quat::IDENTITY, Vec3::ONE, lamp);
    }
    for at in [Vec3::new(7.4, 0.0, -6.2), Vec3::new(16.9, 0.0, -6.2)] {
        rig.turned(Candles, at, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        fx::sprite(rig.out, at + Vec3::Y * 0.5, 0.8, (lamp, 0.7), (0, 0.0, 0.0));
    }
    let fire = Vec3::new(18.3, 0.0, -5.7);
    rig.turned(Brazier, fire, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    fx::sprite(rig.out, fire + Vec3::Y * 1.3, 1.5, (lamp, 0.7), (0, 0.0, 0.0));
    for at in [Vec3::new(4.5, 0.0, -6.2), Vec3::new(0.8, 0.0, -2.6)] {
        gothic::candelabrum(rig.out, at, Quat::IDENTITY, lamp);
    }
    gothic::lamp(rig.out, Vec3::new(0.0, 3.6, 2.6), east, 0.0, gothic::style(Place::Shop).lamp);
    gothic::lamp(rig.out, Vec3::new(20.0, 3.6, -3.6), west, 0.0, gothic::style(Place::Shop).lamp);
}

/// 성 앞면의 창: 가운데, 너비와 높이, 어느 층을 깨면 불이 켜지는지.
fn windows() -> impl Iterator<Item = (Vec3, [f32; 2], Place)> {
    // 1층은 정원, 양 끝은 두 탑, 2층은 가까운 탑, 꼭대기는 심장이 켠다.
    let first = [33.5, 57.0, 63.0, 69.0, 75.0, 91.0, 104.0, 110.0, 116.0].map(|x| (Vec3::new(x, 7.8, -8.0), [2.0, 3.6], Place::Garden));
    let second = [42.0, 49.0, 56.0, 78.0, 85.0, 92.0, 98.5].map(|x| (Vec3::new(x, 19.0, -14.0), [2.0, 4.4], if x < 70.0 { Place::Clock } else { Place::Crystal }));
    let west = [(13.0, 23.0), (17.0, 23.0), (24.5, 21.0), (31.0, 21.0)].map(|(x, y)| (Vec3::new(x, y, -14.0), [1.8, 3.8], Place::Clock));
    let east = [(109.0, 21.0), (115.5, 21.0), (124.0, 27.0), (128.0, 28.5), (132.0, 29.2), (136.0, 28.5)].map(|(x, y)| (Vec3::new(x, y, -14.0), [2.2, 6.0], Place::Crystal));
    let top = [(52.0, 27.0), (58.5, 30.0), (78.0, 30.0), (82.0, 30.0), (88.0, 27.0), (94.0, 27.0)].map(|(x, y)| (Vec3::new(x, y, -20.0), [1.8, 3.6], Place::Heart));
    let keep = [68.7, 79.5].map(|x| (Vec3::new(x, 41.5, -25.4), [1.8, 4.6], Place::Heart));
    first.into_iter().chain(second).chain(west).chain(east).chain(top).chain(keep)
}

/// 정원과 안뜰의 돌은 구운 빛 그대로다.
pub(crate) const WARM: u32 = 0xffffff;
const GLASS: u32 = 0x3f8a92;
const GOLD: u32 = 0xe2a93b;
/// 옥좌를 알리는 일곱 빛깔. 오래된 색유리처럼 깊고 어둡다.
const STAINED: [u32; 7] = [0x65232f, 0x683c23, 0x665828, 0x2c5539, 0x264c68, 0x2d366b, 0x493164];
/// 시계탑의 얼굴, 탑과 돔과 본성의 꼭대기
const DIAL: Vec3 = Vec3::new(10.0, 33.0, -13.9);
const SPIRES: [(Vec3, Place); 3] = [(Vec3::new(10.0, 46.0, -17.0), Place::Clock), (Vec3::new(130.0, 48.0, -17.0), Place::Crystal), (Vec3::new(75.0, 48.0, -25.7), Place::Heart)];
/// 정원을 깨면 깃발이 오르는, 정원 문 양옆의 기둥
const POLES: [Vec3; 2] = [Vec3::new(50.4, 10.5, -7.6), Vec3::new(55.6, 10.5, -7.6)];

/// 성의 큰 홀. 층층의 회랑에 창과 난간을 내고, 시계판과 유리 돔과 장미창을 단다.
pub fn hub(out: &mut Vec<Instance>, level: &Level) {
    crate::rooms::dress(out, level, &THEME);
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    for b in level.blocks.iter().filter(|b| b.look == Look::Prop && b.center.z < -8.0) {
        let top = b.center + Vec3::Y * b.half.y;
        let front = top + Vec3::Z * b.half.z;
        let wide = b.half.x * 2.0;
        // 오를 수 없는 단에는 난간을, 걷는 회랑에는 판석을 얹는다.
        if [28.0, 30.0, 38.0, 44.0].contains(&top.y) {
            // 앞이 더 높은 단에 막힌 난간은 보이지 않는다.
            let edge = front + Vec3::new(0.0, -0.1, 0.1);
            if level.blocks.iter().any(|o| o.look == Look::Prop && ((edge - o.center).abs() - o.half).max_element() < 0.0) {
                continue;
            }
            let count = (wide / 3.0).round().max(1.0);
            rig.material = BRICK;
            for n in 0..count as u32 {
                let at = front + Vec3::new((n as f32 + 0.5) / count * wide - b.half.x, 0.87, -0.2);
                rig.turned(Balustrade, at, Quat::IDENTITY, Vec3::new(wide / count / 2.0, 1.0, 1.0), Vec3::ONE);
            }
            continue;
        }
        if top.y == 46.0 || wide < 1.0 || top.y < 5.0 {
            continue;
        }
        rig.material = STONE;
        rig.turned(Box, top - Vec3::Y * 0.02, Quat::IDENTITY, Vec3::new(wide, 0.14, b.half.z * 2.0), hex(THEME.floor.1));
    }
    // 앞면의 기둥: x, 벽의 z, 밑과 위
    rig.material = STONE;
    let columns = [21.0, 60.0, 72.0, 88.5, 95.0, 101.0, 119.0].map(|x| (x, -8.0, 0.0, 12.0)).into_iter();
    let columns = columns.chain([0.8, 19.2, 120.8, 139.2].map(|x| (x, -8.0, 0.0, 16.5)));
    let columns = columns.chain([39.0, 52.5, 74.5, 88.5, 101.0].map(|x| (x, -14.0, 12.0, 24.0)));
    let columns = columns.chain([0.8, 19.2].map(|x| (x, -14.0, 16.5, 44.0))).chain([120.8, 139.2].map(|x| (x, -14.0, 16.5, 38.0)));
    for (x, z, low, high) in columns.chain([55.0, 85.0].map(|x| (x, -20.0, 24.0, 36.0))).chain([66.6, 83.4].map(|x| (x, -25.4, 36.0, 46.0))) {
        gothic::pillar(rig.out, Vec3::new(x, low, z), Quat::IDENTITY, high - 1.0, true, WARM);
    }
    for (at, size, _) in windows() {
        gothic::window(rig.out, at, Quat::IDENTITY, size, WARM, None);
    }
    // 벽에 늘어뜨린 층마다의 색. 발판이 가로지르면 두 동강 나 보인다.
    rig.material = PLAIN;
    for (x, y, z, place) in [(30.0, 9.0, -8.0, Place::Garden), (107.0, 9.0, -8.0, Place::Garden), (21.5, 22.0, -14.0, Place::Clock), (45.5, 19.5, -14.0, Place::Clock), (81.5, 19.5, -14.0, Place::Crystal), (112.25, 22.0, -14.0, Place::Crystal), (61.8, 32.6, -20.0, Place::Heart), (91.0, 26.8, -20.0, Place::Heart), (72.0, 29.2, -20.0, Place::Heart)] {
        gothic::banner(rig.out, Vec3::new(x, y + 2.2, z), Quat::IDENTITY, 5.2, faded(place) * 0.3);
    }
    // 공의 아래 절반은 탑 속에 묻는다. 탑의 앞면은 z -14다.
    let dome = Vec3::new(130.0, 38.0, -17.0);
    rig.material = GLOW;
    rig.turned(Ball, dome, Quat::IDENTITY, Vec3::new(16.8, 17.4, 5.6), hex(GLASS));
    rig.out.last_mut().expect("방금 넣었다").form = GLAZED;
    rig.material = PLAIN;
    rig.turned(Ribs, dome, Quat::IDENTITY, Vec3::new(8.5, 8.8, 3.02), Vec3::ONE);
    rig.turned(TowerDial, DIAL, Quat::IDENTITY, Vec3::splat(6.0), Vec3::ONE);
    // 옥좌 문 뒤에는 본성의 벽이 없어 색유리 테로 자리를 알린다. 벽이나 기둥을 세우면 전망대의 화면을 가린다.
    let gate = Vec3::new(62.4, 36.0, -25.2);
    rig.material = STONE;
    for x in [-2.4, 2.4] {
        rig.turned(Box, gate + Vec3::new(x, 1.25, 0.0), Quat::IDENTITY, Vec3::new(0.4, 2.5, 0.3), hex(THEME.trim));
    }
    rig.material = PLAIN;
    for n in 0..14 {
        let turn = Quat::from_rotation_z((6.5 - n as f32) / 14.0 * PI);
        pane(rig.out, gate + Vec3::Y * 2.5 + turn * Vec3::Y * 2.4, turn, [0.54, 0.36], STAINED[6 - n / 2]);
    }
    // 심장 문 위의 장미창
    rig.turned(Rose, Vec3::new(74.0, 42.8, -25.4), Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    rig.turned(RoseGlass, Vec3::new(74.0, 42.8, -25.4), Quat::IDENTITY, Vec3::ONE, hex(0x3d4664));

    // 홀을 길게 보는 눈길의 끝과, 전망대가 보는 남쪽 벽에 달빛을 머금은 큰 장미창을 단다.
    for (x, z, turn) in [(-0.8, 9.0, FRAC_PI_2), (140.8, 9.0, -FRAC_PI_2), (57.0, 26.8, PI)] {
        let (at, turn) = (Vec3::new(x, if turn == PI { 27.5 } else { 24.0 }, z), Quat::from_rotation_y(turn));
        rig.material = BRICK;
        rig.turned(Rose, at, turn, Vec3::new(4.2, 4.2, 2.0), Vec3::ONE);
        rig.material = GLOW;
        rig.turned(RoseGlass, at, turn, Vec3::new(4.2, 4.2, 1.0), hex(0x6f9ae0) * 1.3);
    }
    // 문은 촛대 사이에 선다. 문마다의 색은 문틀의 룬이 띤다.
    let lamp = hex(gothic::style(Place::Hub).lamp);
    let floor = level.floor.as_ref().expect("성의 층이다");
    // 옥좌 문의 촛대는 전망대의 눈앞이라 불꽃만 떠 보인다.
    for door in floor.doors.iter().filter(|d| d.to != Place::Throne) {
        // 정원 문의 곁에는 깃발의 기둥이 먼저 서 있다.
        let (wide, z) = if door.to == Place::Garden { (4.7, 1.2) } else { (2.6, -0.3) };
        for side in [-wide, wide] {
            gothic::candelabrum(rig.out, door.pos + Vec3::new(side, 0.0, z), Quat::IDENTITY, lamp);
        }
    }
    // 문이 없는 벽 앞의 어둠을 촛불로 끊는다. 카메라가 서는 남쪽에는 세우지 않고,
    // 벽에 붙이면 돌의 물기가 번쩍이므로 떼어 놓는다.
    let walls = [37.5, 63.0, 79.5, 90.8, 105.0, 121.5].map(|x| (x, -5.4));
    // 장미창 밑에도 두 자루씩 세운다. 서쪽은 처음 서는 자리의 눈앞을 비킨다.
    for (x, z) in walls.into_iter().chain([(2.0, 13.5), (2.0, 20.0), (138.0, 4.5), (138.0, 13.5)]) {
        gothic::candelabrum(rig.out, Vec3::new(x, 0.0, z), Quat::IDENTITY, lamp);
    }
    // 천장의 칸 가운데마다 낮게 드리운 샹들리에. 바람기둥이 선 x 110은 비운다.
    rig.material = PLAIN;
    for x in [6.9, 35.5, 90.7, 133.1] {
        let hook = Vec3::new(x, 13.0, 6.0);
        rig.turned(Chandelier, hook, Quat::IDENTITY, Vec3::splat(1.8), Vec3::ONE);
        gothic::flames(rig.out, Flames, hook, Quat::IDENTITY, Vec3::splat(1.8), lamp);
        rig.turned(Cylinder, hook.with_y(37.25), Quat::IDENTITY, Vec3::new(0.07, 48.5, 0.07), hex(0x14161a));
    }
    // 모리의 짐과, 샘과 꼭대기의 의자
    for (shape, at, turn, size, tint) in [
        (Sacks, Vec3::new(27.2, 0.0, -7.0), 0.3, 0.9, WARM),
        (Backpack, Vec3::new(30.8, 0.0, -6.8), 2.8, 1.4, WARM),
        (Telescope, Vec3::new(56.9, 36.0, -20.9), 0.4, 1.4, WARM),
        (HighChair, Vec3::new(70.4, 36.0, -24.4), 0.0, 1.15, WARM),
        (HighChair, Vec3::new(73.6, 0.0, 9.6), 3.6, 1.15, WARM),
    ] {
        rig.turned(shape, at, Quat::from_rotation_y(turn), Vec3::splat(size), hex(tint));
    }
    for [west, east, north, south, top] in MOUNDS {
        turf(&mut rig, Vec3::new((west + east) / 2.0, top, (north + south) / 2.0), (east - west) / 2.0, (south - north) / 2.0);
    }
    // 넓은 바닥을 천장의 칸을 따라 짙은 돌띠로 나누고, 빈 칸에는 장미 문양을 박는다.
    rig.material = STONE;
    let band = hex(0x5c636a);
    for z in [-3.0, 13.6] {
        rig.turned(Box, Vec3::new(70.0, -0.09, z), Quat::IDENTITY, Vec3::new(139.0, 0.21, 0.7), band);
    }
    for n in 0..=10 {
        rig.turned(Box, Vec3::new(n as f32 * 14.0, -0.09, 5.3), Quat::IDENTITY, Vec3::new(0.7, 0.2, 15.9), band);
    }
    for x in [21.0, 49.0, 91.0, 133.0] {
        crate::crystal::piece(&mut rig, RoseInlay, Vec3::new(x, 0.0, 5.3), Quat::IDENTITY, Vec3::new(1.3, 0.4, 1.3), hex(0x76858f));
    }
    // 분수. 남쪽에서 보는 눈앞을 막지 않게 낮고, 폭은 `sim::hub`의 턱과 같다.
    let pool = Vec3::new(70.0, 0.0, 5.0);
    rig.material = STONE;
    rig.turned(Fountain, pool, Quat::IDENTITY, Vec3::new(1.9, 1.2, 1.9), Vec3::ONE);
    rig.material = PLAIN;
    rig.turned(Cylinder, pool + Vec3::Y * 0.2, Quat::IDENTITY, Vec3::new(3.0, 0.06, 3.0), hex(0x1c3c4c));
    rig.turned(Cylinder, pool + Vec3::Y * 0.97, Quat::IDENTITY, Vec3::new(1.48, 0.04, 1.48), hex(0x2a5668));
}

/// 층의 천 빛깔을 오래된 천처럼 바랜 것. 그대로 쓰면 잿빛 홀에서 너무 튄다.
fn faded(place: Place) -> Vec3 {
    let cloth = hex(theme(place).cloths[1]);
    cloth.lerp(Vec3::splat(cloth.element_sum() / 3.0), 0.45)
}

/// 납 테를 두른 색유리 한 장. `size`는 테까지의 너비와 높이다.
fn pane(out: &mut Vec<Instance>, at: Vec3, turn: Quat, [wide, tall]: [f32; 2], color: u32) {
    let mut rig = Rig::new(out, at, turn);
    rig.part(Box, [0.0; 3], [wide * 1.04, tall * 1.04, 0.1], 0x14161a);
    rig.material = GLOW;
    rig.part(Box, [0.0; 3], [wide * 0.86, tall * 0.86, 0.14], color);
    rig.out.last_mut().expect("방금 넣었다").form = GLAZED;
}

/// 깬 층만큼 깨어나는 성. 들어설 때마다 창에 서쪽부터 불이 번지고 깃발이 기둥을 오른다.
pub fn awake(out: &mut Vec<Instance>, world: &World, time: f32) {
    let done = |place: Place| world.party.cleared.contains(&place);
    let since = world.time() as f32 * DT;
    let mut rig = Rig { material: GLOW, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    for (at, size, place) in windows() {
        let lit = ((since * 45.0 - at.x) / 12.0).clamp(0.0, 1.0);
        if done(place) && lit > 0.0 {
            let flicker = 0.92 + (time * 1.7 + at.x * 3.1).sin() * 0.08;
            gothic::glass(rig.out, at + Vec3::Z * 0.02, Quat::IDENTITY, size, hex(0x3d4664).lerp(hex(0xffa63c) * flicker, lit), GLOW);
        }
    }
    if done(Place::Heart) {
        rig.turned(RoseGlass, Vec3::new(74.0, 42.8, -25.37), Quat::IDENTITY, Vec3::ONE, hex(0xff9ac8) * (0.9 + (time * 2.2).sin() * 0.1));
    }
    if done(Place::Throne) {
        // 노래를 나눠 부르기로 한 뒤로는 홀의 천장 밑에 무지개가 떠 있다.
        for (n, i) in (0..7).flat_map(|n| (0..24).map(move |i| (n, i))) {
            let far = 26.0 - n as f32 * 0.7;
            let turn = Quat::from_rotation_z((11.5 - i as f32) / 24.0 * PI);
            pane(rig.out, Vec3::new(70.0, 30.0, -19.9) + turn * Vec3::Y * far, turn, [far * PI / 24.0, 0.7], STAINED[n]);
        }
    }
    // 깃발: 정원은 문 양옆, 나머지는 저마다의 꼭대기에서 오른다.
    rig.material = PLAIN;
    let flags = POLES.map(|p| (p, 10.5, Place::Garden)).into_iter().chain(SPIRES.map(|(p, place)| (p + Vec3::Y * 4.0, 6.0, place)));
    for (top, tall, place) in flags {
        rig.turned(Pole, top - Vec3::Y * tall, Quat::IDENTITY, Vec3::new(1.6, tall / 4.0, 1.6), Vec3::ONE);
        if done(place) {
            let up = (since / 2.5).min(1.0);
            let wave = Quat::from_rotation_y((time * 2.6 + top.x).sin() * 0.25);
            let at = top - Vec3::Y * (1.3 + (1.0 - up) * (tall - 3.0));
            rig.turned(Streamer, at, wave, Vec3::new(1.25, 1.45, 1.0 + (time * 4.0).sin() * 0.6), faded(place) * 0.8);
        }
    }
    // 불이 돌아오기 전에는 시계도 멎어 있다.
    let hour = if done(Place::Clock) { time } else { 0.0 };
    for (long, thick, turn) in [(4.0, 1.6, hour * 0.5), (2.7, 2.2, hour * 0.5 / 12.0 + 1.0)] {
        let turn = Quat::from_rotation_z(-turn);
        rig.turned(Pole, DIAL + Vec3::Z * 0.45, turn, Vec3::new(thick, long / 4.2, 0.5), hex(DARK) * 6.0);
    }
    for (x, y, wide, way) in [(17.0, 37.8, 1.6, 0.6), (3.0, 38.6, 1.9, -0.5), (17.2, 28.4, 1.3, -0.8)] {
        rig.turned(Gear, Vec3::new(x, y, -13.8), Quat::from_rotation_z(hour * way), Vec3::new(wide, wide, 0.8), hex(GOLD));
    }
    // 물이 돌아오면 분수가 솟는다.
    if done(Place::Crystal) {
        rig.material = GLOW;
        for i in 0..24 {
            let life = (time * 0.8 + i as f32 / 24.0).fract();
            let turn = Quat::from_rotation_y(i as f32 * 2.4);
            let at = Vec3::new(70.0, 1.0 + life * 3.2 - life * life * 4.0, 5.0) + turn * Vec3::X * life * 1.3;
            rig.turned(Ball, at, Quat::IDENTITY, Vec3::splat(0.08), hex(0x8fb8cc));
        }
    }
}

/// 보스가 만든 물건. 생길 때 자라나고 사라지기 전에 줄어든다.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, time: f32) {
    let grown = (p.ticks as f32 / 15.0).min((p.life - p.ticks) as f32 / 40.0).clamp(0.05, 1.0);
    if p.kind == PropKind::Bale {
        // 바람에 밀리면 구르고, 날아가는 동안에는 빙글빙글 돈다.
        let roll = if p.flung.is_some() { time * 14.0 } else { -at.x / p.size };
        let mut rig = Rig::new(out, at, Quat::from_rotation_y(0.35) * Quat::from_rotation_z(roll));
        rig.turned(Bale, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(p.size * grown), Vec3::ONE);
        return;
    }
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    let up = grown;
    rig.part(Pole, [0.0, -at.y, -0.12], [1.2, at.y * up / 4.2, 1.2], WARM);
    rig.part(Paver, [0.0, -at.y, -0.12], [1.5 * up, 2.0, 1.5 * up], WARM);
    // 멈추면 잿빛으로 고개를 떨구고, 다시 돌기 전에는 떤다.
    let (turn, color) = match p.down {
        0 => (Quat::from_rotation_z(time * 9.0), Vec3::ONE),
        left => (Quat::from_rotation_x(0.35) * Quat::from_rotation_z(if left < 60 { (time * 25.0).sin() * 0.15 } else { 0.0 }), Vec3::splat(0.3)),
    };
    rig.turned(Pinwheel, Vec3::ZERO, turn, Vec3::splat(p.size * up), color);
    if p.down == 0 {
        // 보스를 도는 고리와 같은 빛깔로 지키는 장치임을 알린다.
        rig.material = GLOW;
        let wide = p.size * 2.9 * up;
        rig.turned(Ring, Vec3::NEG_Z * 0.1, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide, 0.8, wide), hex(0xcdb8ff));
    }
}

/// 언덕을 가로지르는 바람 줄기와 나뭇잎. 바람이 세지기 전에는 느리고 성기게 보이고, 풍차의 뒤는 비어 있다.
pub(crate) fn gale(out: &mut Vec<Instance>, b: &Boss, time: f32) {
    const LONG: f32 = 48.0;
    let strong = BLOW.contains(&b.ticks);
    let center = sim::garden::hill::center(b);
    let turn = Quat::from_rotation_arc(Vec3::X, b.facing);
    hill::lee(out, center, b.facing);
    let mut rig = Rig::new(out, center, turn);
    for n in 0..if strong { 110 } else { 50 } {
        let seed = n as f32 * 0.618;
        let along = (time * if strong { 0.42 } else { 0.2 } + seed).fract() - 0.5;
        let at = Vec3::new(along * LONG, 0.3 + (seed * 7.3).fract() * 3.0, (seed * 3.7).fract() * 40.0 - 20.0);
        if at.x > 0.0 && at.x < LEE && at.z.abs() < sim::garden::hill::TOWER[0] || at.length() > sim::garden::hill::RIM {
            continue;
        }
        if n % 2 == 0 {
            // 머리가 밝은 줄기라 멈춘 화면에서도 부는 쪽이 보인다.
            let (wide, long) = if strong { (0.34, 4.6) } else { (0.2, 2.4) };
            fx::trail(rig.out, center + turn * at, b.facing, (wide, long), (hex(0xdff6ff), 0.9), n * 29);
        } else {
            rig.material = PLAIN;
            let spin = Quat::from_rotation_y(time * 5.0 + seed) * Quat::from_rotation_x(time * 7.0 + seed);
            rig.turned(Petal, at, spin, Vec3::splat(0.75), hex([0x7fc94a, 0xf2b632][n as usize / 2 % 2]));
        }
    }
}

/// 바닥에 미리 그리는 자리. 낮게 달려올 길과 부채가 날아갈 줄이다.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, at: Vec3) {
    if let Some(path) = lane(b) {
        // 땅에 선 사람의 가운데가 이 띠에 들면 맞는다. 갈매기가 달릴 쪽으로 흐르고, 지나간 자리는 지워진다.
        fx::bend(out, path.center, (path.radius, LANE_HALF), [path.from + (path.to - path.from) * rushed(b), path.to], true);
    }
    if aimed(b) {
        let shots = fan(b.level);
        for n in 0..shots {
            let way = Quat::from_rotation_y((n as f32 - (shots - 1) as f32 / 2.0) * FAN_GAP) * b.facing;
            fx::lane(out, at.with_y(0.0) + way * 1.5, way, (8.0, 0.14), (hex(DANGER), 0.9), 1.0);
        }
    }
}

/// 떠도는 회오리. 자라는 동안은 가늘고, 바닥의 테가 맞는 자리다. 앞의 화살표가 갈 쪽이다.
pub fn twister(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, time: f32) {
    let grown = (h.ticks as f32 / h.wait as f32).min(1.0).min((h.life - h.ticks) as f32 / 20.0);
    // 물을 머금을수록 푸르게 짙어진다. 다 젖으면 얼릴 수 있다.
    let wet = 1.0 - h.reach;
    let (wide, tall) = (h.size * 2.74 * grown, TWISTER_HEIGHT * (0.35 + 0.65 * grown));
    fx::floor(out, at + Vec3::Y * 0.05, h.size * 2.4, (hex(DANGER), 1.0), (2, 0.0));
    fx::lane(out, at + h.way.normalize_or(Vec3::X) * h.size * 1.3, h.way, (1.8, 0.65), (hex(DANGER), 0.9), 1.0);
    // 씨앗은 자리에서 나와야 하지만 움직이면 무늬가 튀므로 갈 쪽에서 얻는다.
    let seed = (h.way.x * 40.0 + h.way.z * 90.0) as i32 as u32;
    fx::bulk(out, (Bulk::Twister, Style::Tint(hex(0xbfeee4).lerp(hex(0x2f86ad), wet))), at + Vec3::Y * (tall / 2.0 + 0.03), Quat::IDENTITY, Vec3::new(wide, tall, wide), 1.0, (seed, 0.0));
    let mut rig = Rig::new(out, at, Quat::IDENTITY);
    for n in 0..14 {
        // 밑동을 도는 돌과 흙덩이
        let luck = random(n + 6300);
        let up = (time * (0.5 + 0.4 * luck) + luck * 7.0).fract();
        let turn = Quat::from_rotation_y(-time * (6.0 + 3.0 * luck) + n as f32 * 2.4);
        let size = (0.07 + 0.12 * random(n + 6340)) * grown * ((1.0 - up) * 5.0).min(1.0);
        rig.turned(Rock, turn * Vec3::X * wide / 2.0 * (0.85 - 0.35 * up) + Vec3::Y * (0.08 + up * up * 1.7), turn * Quat::from_rotation_x(time * 6.0 + luck * 9.0), Vec3::splat(size), hex([0x6f5a42, 0x857a6c][n as usize % 2]));
    }
    for n in 0..9 {
        // 빨려 올라가는 잎
        let up = (time * 0.45 + n as f32 / 9.0).fract();
        let turn = Quat::from_rotation_y(-time * 8.0 + n as f32 * TAU / 3.5);
        let far = wide / 2.0 * (0.35 + 0.65 * up);
        rig.turned(Petal, turn * Vec3::X * far + Vec3::Y * (0.2 + up * tall * 0.95), turn * Quat::from_rotation_x(time * 7.0 + n as f32), Vec3::splat(0.42 * grown * (up * 6.0).min(1.0).min((1.0 - up) * 6.0)), hex([0x7fc94a, 0xf2b632][n % 2]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 층을 하나 깰 때마다 불과 깃발이 늘고, 도형은 한 방의 한도를 넘지 않는다.
    #[test]
    fn castle_wakes_floor_by_floor() {
        let mut world = World::new(Level::of(Place::Hub));
        world.join(0);
        // 들어선 뒤 불이 동쪽 끝까지 번질 때까지
        (0..240).for_each(|_| world.step([sim::Input::default(); 2]));
        let count = |w: &World| {
            let mut out = vec![];
            awake(&mut out, w, 4.0);
            out.len()
        };
        let mut before = count(&world);
        for place in [Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Throne] {
            world.party.cleared.push(place);
            let now = count(&world);
            assert!(now > before, "{place:?}");
            before = now;
        }
        assert!(crate::models::scenery(&world.level, world.room()).len() + before < 12_000);
    }
}
