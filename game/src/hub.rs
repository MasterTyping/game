//! 안뜰, 곧 성의 큰 홀.

pub mod works;

use glam::{Quat, Vec3, Vec4};
use sim::castle::Place;
use sim::chat::Folk;
use sim::hub::stairs::{BAYS, CORNERS, FLIGHTS, KEEP, STAND, TRIBUNES, TURRETS};
use sim::level::{Level, Look};
use sim::{DT, World};
use std::f32::consts::{FRAC_PI_2, PI};

use crate::dressing::gothic;
use crate::fx;
use crate::garden::{THEME, WARM};
use crate::models::{DARK, Rig, hex, instance, theme};
use crate::render::{BRICK, GLAZED, GLOW, Instance, PLAIN, RUNNING, STONE};
use crate::shapes::Shape::*;

/// 성 앞면의 창: 가운데, 너비와 높이, 어느 층을 깨면 불이 켜지는지.
fn windows() -> impl Iterator<Item = (Vec3, [f32; 2], Place)> {
    // 1층은 정원, 양 끝은 두 탑, 2층은 가까운 탑, 꼭대기는 심장이 켠다.
    let first = [57.0, 63.0, 69.0, 75.0, 91.0, 116.6].map(|x| (Vec3::new(x, 7.8, -8.0), [2.0, 3.6], Place::Garden));
    let second = [42.0, 49.0, 56.0, 78.0, 85.0, 92.0, 98.5].map(|x| (Vec3::new(x, 19.0, -14.0), [2.0, 4.4], if x < 70.0 { Place::Clock } else { Place::Crystal }));
    let west = [(12.2, 23.0), (15.8, 23.0), (24.5, 21.0), (31.0, 21.0)].map(|(x, y)| (Vec3::new(x, y, -14.0), [1.8, 3.8], Place::Clock));
    let east = [(109.0, 21.0), (115.5, 21.0), (124.0, 27.0), (128.0, 28.5), (132.0, 29.2), (136.0, 28.5)].map(|(x, y)| (Vec3::new(x, y, -14.0), [2.2, 6.0], Place::Crystal));
    let top = [(52.0, 27.0), (58.5, 30.0), (78.0, 30.0), (82.0, 30.0), (88.0, 27.0), (94.0, 27.0)].map(|(x, y)| (Vec3::new(x, y, -20.0), [1.8, 3.6], Place::Heart));
    let keep = [68.7, 79.5].map(|x| (Vec3::new(x, 41.5, -25.4), [1.8, 4.6], Place::Heart));
    first.into_iter().chain(second).chain(west).chain(east).chain(top).chain(keep)
}

const GLASS: u32 = 0x3f8a92;
const GOLD: u32 = 0xe2a93b;
/// 옥좌를 알리는 일곱 빛깔. 오래된 색유리처럼 깊고 어둡다.
const STAINED: [u32; 7] = [0x65232f, 0x683c23, 0x665828, 0x2c5539, 0x264c68, 0x2d366b, 0x493164];
/// 시계탑의 얼굴, 탑과 돔과 본성의 꼭대기
const DIAL: Vec3 = Vec3::new(10.0, 33.0, -13.9);
const SPIRES: [(Vec3, Place); 3] = [(Vec3::new(10.0, 46.0, -17.0), Place::Clock), (Vec3::new(130.0, 48.0, -17.0), Place::Crystal), (Vec3::new(75.0, 48.0, -25.7), Place::Heart)];
/// 정원을 깨면 깃발이 오르는, 정원 문 양옆의 기둥
const POLES: [Vec3; 2] = [Vec3::new(50.4, 10.5, -7.6), Vec3::new(55.6, 10.5, -7.6)];

/// 정원지기 모리. 이야기하는 동안은 두 사람 쪽으로 돌아선다.
pub fn keeper(out: &mut Vec<Instance>, world: &World, folk: &Folk, time: f32) {
    let near: Vec<Vec3> = world.players.iter().flatten().map(|p| p.pos - folk.pos).collect();
    let yaw = if world.talk.is_some() && !near.is_empty() { near.iter().sum::<Vec3>() } else { Vec3::new(0.35, 0.0, 1.0) };
    // 늙은 숨을 쉬느라 천천히 부푼다. 발은 바닥에 붙어 있다.
    let (turn, tall) = (Quat::from_rotation_y((-yaw.x).atan2(-yaw.z)), 1.3 * (1.0 + (time * 1.3).sin() * 0.006));
    let at = folk.pos + Vec3::Y * 1.22 * tall;
    out.push(instance(Mole, at, turn, Vec3::splat(tall), Vec4::ONE, PLAIN));
    // 안경 속에서 타는 눈
    for side in [-0.165, 0.165] {
        out.push(instance(Ball, at + turn * Vec3::new(side, 0.553, -0.625) * tall, Quat::IDENTITY, Vec3::splat(0.05), hex(0xffa040).extend(1.0), GLOW));
    }
    // 지팡이에 건 등불. 자리는 `bosses.py`의 등과 같다.
    let lamp = at + turn * Vec3::new(1.07, 0.58, -0.54) * tall;
    let waver = 1.0 + 0.10 * (time * 7.3).sin() * (time * 3.1).sin();
    out.push(instance(Ball, lamp, Quat::IDENTITY, Vec3::new(0.10, 0.19, 0.10) * waver, hex(0xffa040).extend(1.0), GLOW));
    fx::sprite(out, lamp, 1.7 * waver, (hex(0xff8a30), 0.55), (0, 0.0, 0.0));
}

/// 성의 큰 홀. 층층의 회랑에 창과 난간을 내고, 시계판과 유리 돔과 장미창을 단다.
pub fn decor(out: &mut Vec<Instance>, level: &Level) {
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
    let columns = [21.0, 60.0, 72.0, 88.5, 95.0, 119.0].map(|x| (x, -8.0, 0.0, 12.0)).into_iter();
    let columns = columns.chain([19.2, 120.8, 139.2].map(|x| (x, -8.0, 0.0, 16.5)));
    let columns = columns.chain([52.5, 88.5].map(|x| (x, -14.0, 12.0, 24.0)));
    let columns = columns.chain([(0.8, -14.0, 16.5, 44.0), (139.2, -14.0, 16.5, 38.0)]);
    for (x, z, low, high) in columns.chain([55.0, 85.0].map(|x| (x, -20.0, 24.0, 36.0))).chain([66.6, 83.4].map(|x| (x, -25.4, 36.0, 46.0))) {
        gothic::pillar(rig.out, Vec3::new(x, low, z), Quat::IDENTITY, high - 1.0, true, WARM);
    }
    for (at, size, _) in windows() {
        gothic::window(rig.out, at, Quat::IDENTITY, size, WARM, None);
    }
    // 벽에 늘어뜨린 층마다의 색. 발판이 가로지르면 두 동강 나 보인다.
    rig.material = PLAIN;
    for (x, y, z, place) in [(30.0, 9.0, -8.0, Place::Garden), (112.4, 9.0, -8.0, Place::Garden), (27.75, 22.0, -14.0, Place::Clock), (45.5, 19.5, -14.0, Place::Clock), (81.5, 19.5, -14.0, Place::Crystal), (112.25, 22.0, -14.0, Place::Crystal), (61.8, 32.6, -20.0, Place::Heart), (91.0, 26.8, -20.0, Place::Heart), (72.0, 29.2, -20.0, Place::Heart)] {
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
    // 전망대와 샘가에서 돌아보는 남쪽 벽. 객석 위에 높은 창과 기둥과 바랜 천을 건다.
    // 샘 뒤의 먼 화면은 벽 밖에서 들여다보므로 가운데는 비운다.
    let back = Quat::from_rotation_y(PI);
    for x in [16.0, 28.0, 112.0, 124.0] {
        gothic::pillar(rig.out, Vec3::new(x, 0.0, sim::hub::SOUTH), back, 22.0, true, WARM);
    }
    for x in [22.0, 36.0, 45.0, 95.0, 104.0, 118.0] {
        gothic::window(rig.out, Vec3::new(x, 12.5, sim::hub::SOUTH), back, [2.6, 6.4], WARM, Some(hex(0x2c3a58)));
    }
    for (x, place) in [(31.8, Place::Garden), (40.5, Place::Clock), (99.5, Place::Crystal), (108.2, Place::Heart)] {
        gothic::banner(rig.out, Vec3::new(x, 14.0, sim::hub::SOUTH), back, 7.0, faded(place) * 0.3);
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
    let walls = [63.0, 79.5, 90.8, 121.5].map(|x| (x, -5.4));
    // 장미창 밑에도 두 자루씩 세운다. 서쪽은 처음 서는 자리의 눈앞을 비킨다.
    for (x, z) in walls.into_iter().chain([(2.0, 13.5), (2.0, 20.0), (138.0, 4.5), (138.0, 13.5)]) {
        gothic::candelabrum(rig.out, Vec3::new(x, 0.0, z), Quat::IDENTITY, lamp);
    }
    // 천장의 칸 가운데마다 낮게 드리운 샹들리에. 바람기둥이 선 x 110은 비운다.
    rig.material = PLAIN;
    // 가운데의 둘은 계단을 오르는 사람과 화면 사이에 걸리지 않게 객석 쪽으로 물린다.
    for (x, z) in [(6.9, 6.0), (28.0, 18.5), (112.0, 18.5), (133.1, 6.0)] {
        let hook = Vec3::new(x, 13.0, z);
        rig.turned(Chandelier, hook, Quat::IDENTITY, Vec3::splat(1.8), Vec3::ONE);
        gothic::flames(rig.out, Flames, hook, Quat::IDENTITY, Vec3::splat(1.8), lamp);
        rig.turned(Cylinder, hook.with_y(37.25), Quat::IDENTITY, Vec3::new(0.07, 48.5, 0.07), hex(0x14161a));
    }
    // 모리의 짐과, 꼭대기의 의자
    for (shape, at, turn, size, tint) in [
        (Sacks, Vec3::new(27.2, 0.0, -7.0), 0.3, 0.9, WARM),
        (Backpack, Vec3::new(29.0, 0.0, -6.6), 2.8, 1.4, WARM),
        (Telescope, Vec3::new(56.9, 36.0, -20.9), 0.4, 1.4, WARM),
        (HighChair, Vec3::new(70.4, 36.0, -24.4), 0.0, 1.15, WARM),
    ] {
        rig.turned(shape, at, Quat::from_rotation_y(turn), Vec3::splat(size), hex(tint));
    }
    // 휜 계단과 둥근 망루들. 모형의 길이는 `sim::hub::stairs`의 수와 같다.
    rig.material = STONE;
    let stone = hex(THEME.trim) * 3.6;
    for (shape, f) in [StairWest, StairEast, StairClock, StairCrystal, StairHighWest, StairHighEast, StairPeak].into_iter().zip(&FLIGHTS) {
        rig.turned(shape, f.from, Quat::IDENTITY, Vec3::ONE, stone);
    }
    for (top, radius, low) in BAYS {
        rig.turned(Bastion, top.with_y(low), Quat::IDENTITY, Vec3::new(radius / 5.0, (top.y - low) / 12.0, radius / 5.0), stone);
    }
    for (at, radius, tall) in TURRETS {
        let (wide, floors) = (radius / 2.2, (tall / 6.0).round());
        rig.turned(BartizanFoot, at, Quat::IDENTITY, Vec3::splat(wide), stone);
        for n in 0..floors as u32 {
            rig.turned(Bartizan, at + Vec3::Y * n as f32 * tall / floors, Quat::IDENTITY, Vec3::new(wide, tall / floors / 6.0, wide), stone);
        }
        rig.turned(BartizanRoof, at + Vec3::Y * tall, Quat::IDENTITY, Vec3::splat(wide), stone);
    }
    for (at, radius) in CORNERS {
        let turn = Quat::from_rotation_y(if at.x < 70.0 { PI * 0.75 } else { PI * 1.25 });
        for n in 0..3 {
            rig.turned(Bastion, at + Vec3::Y * n as f32 * KEEP / 3.0, turn, Vec3::new(radius / 5.0, KEEP / 36.0, radius / 5.0), stone);
        }
    }
    for x in TRIBUNES {
        rig.turned(Tribune, Vec3::new(x, 0.0, STAND), Quat::IDENTITY, Vec3::ONE, stone);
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
        for (y, wide, color) in [(0.235, 3.0, 0x1c3c4c), (0.995, 1.48, 0x2a5668)] {
            rig.turned(Cylinder, Vec3::new(70.0, y, 5.0), Quat::IDENTITY, Vec3::new(wide, 0.01, wide), hex(color));
            rig.out.last_mut().expect("방금 놓았다").form = RUNNING;
        }
        for i in 0..36 {
            let life = (time * 0.8 + i as f32 / 36.0).fract();
            let turn = Quat::from_rotation_y(i as f32 * 2.4);
            let arc = |life: f32| Vec3::new(70.0, 1.0 + life * 3.2 - life * life * 4.0, 5.0) + turn * Vec3::X * life * 1.3;
            fx::sprite(rig.out, arc(life), 0.24, (hex(0xbfe4f4), 0.9), (5, i as f32 / 36.0, life));
            fx::trail(rig.out, arc(life), arc(life + 0.02) - arc(life), (0.09, 0.5), (hex(0x9cd0e8), 0.6), i);
        }
        for i in 0..5 {
            let life = (time * 1.1 + i as f32 / 5.0).fract();
            let turn = Quat::from_rotation_y(i as f32 * 2.4 + (time * 1.1 + i as f32 / 5.0).floor() * 1.7);
            fx::splash(rig.out, Vec3::new(70.0, 0.24, 5.0) + turn * Vec3::X * 1.1, 0.7, (i, life));
        }
        fx::floor(rig.out, Vec3::new(70.0, 0.25, 5.0), 3.2, (hex(0x8fd0e8), 0.35), (3, 0.0));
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

    /// 계단의 그림이 밟는 자리에 있다. `hub.py`의 수와 `stairs.rs`의 수가 어긋나면 발이 뜨거나 묻힌다.
    #[test]
    fn stairs_lie_where_they_are_trodden() {
        let meshes = crate::shapes::build();
        for (shape, f) in [StairWest, StairEast, StairClock, StairCrystal, StairHighWest, StairHighEast, StairPeak].into_iter().zip(&FLIGHTS) {
            let range = meshes.ranges[shape as usize].clone();
            let part = &meshes.vertices[range.start as usize..range.end as usize];
            for n in 1..60 {
                let at = f.at(n as f32 / 60.0) - f.from;
                let top = part.chunks(3).filter_map(|t| {
                    let [a, b, c] = [0, 1, 2].map(|k| t[k].position - at.with_y(0.0));
                    let [u, v, w] = [(b, c), (c, a), (a, b)].map(|(p, q)| p.x * q.z - p.z * q.x);
                    let all = u + v + w;
                    (all.abs() > 1e-6 && [u, v, w].iter().all(|k| k * all >= 0.0)).then(|| (a.y * u + b.y * v + c.y * w) / all)
                }).fold(f32::MIN, f32::max);
                assert!((top - at.y).abs() < 0.2, "{shape:?} {n}: {top} {}", at.y);
            }
        }
    }
}
