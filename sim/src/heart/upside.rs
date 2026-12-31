//! 거꾸로 선 성. 성 한 채가 통째로 뒤집혀, 윗길은 둥근 천장의 등을 밟는 길이고 샹들리에는 나무처럼 선다.
//! 동쪽 끝의 구르는 방에 떨어져 방을 뒤집으면, 거꾸로 매달린 첨탑 밑의 둑길을 지나 서쪽 문으로 돌아온다.

use glam::{EulerRot, Quat, Vec2, Vec3};

use super::layout::{EAVES, INVERT, PIT, SKY, SPIN, WINDOW, blade, coins, curtain, hook, stone, unseen};
use super::drum;
use crate::camera::{BEHIND, Pose, Shot, View, Way};
use crate::level::{Block, EnemyKind, Level, Look};
use crate::rooms::{bell, slide};
use crate::rpg::Ware;
use crate::World;

/// 윗길의 천장 궁륭: 서쪽과 동쪽의 용마루, 그 사이가 가라앉은 깊이. 0이면 평평한 층계참이다.
pub const VAULTS: [([f32; 2], f32); 8] = [
    ([0.0, 14.0], 0.0),
    ([17.5, 30.0], 1.0),
    ([33.5, 40.0], 0.0),
    ([60.0, 74.0], 1.1),
    ([86.0, 104.0], 0.0),
    ([104.0, 114.0], 0.9),
    ([114.0, 126.0], 1.1),
    ([126.0, 136.0], 0.9),
];
/// 궁륭의 가운데 바닥의 반폭과, 가장자리가 들린 각도와 길이.
pub const FLOOR: f32 = 3.6;
pub const RIB: [f32; 2] = [0.42, 2.7];
/// 궁륭 사이의 골. 바닥에 가시가 깔려 있다.
pub const CHASMS: [[f32; 2]; 4] = [[14.0, 17.5], [30.0, 33.5], [40.0, 60.0], [74.0, 86.0]];
pub const SUNK: f32 = 5.0;
/// 아랫길의 물굽이: 구덩이 위의 둑길이 지나는 자리. 동쪽부터 적는다.
pub const BENDS: [&[Vec3]; 2] = [
    &[Vec3::new(121.0, 0.0, 0.0), Vec3::new(113.0, 1.0, 5.0), Vec3::new(104.5, 2.0, 5.0), Vec3::new(97.0, 1.0, -3.6), Vec3::new(91.0, 0.0, -2.0)],
    &[Vec3::new(51.0, 0.0, 0.0), Vec3::new(45.5, -1.0, -5.0), Vec3::new(39.5, -1.0, -5.0), Vec3::new(35.0, 0.0, 0.0)],
];
/// 둑길의 반폭과, 아랫길의 반듯한 바닥(서쪽과 동쪽 끝, z의 반폭).
pub const WIDE: f32 = 2.6;
pub const PADS: [([f32; 2], f32); 4] = [([0.0, 36.0], 6.0), ([50.0, 74.0], 6.0), ([88.0, 92.0], 6.0), ([120.0, 136.0], 6.0)];
/// 아랫길이 지나는 넓은 구덩이의 반폭.
pub const HOLLOW: f32 = 12.0;
/// 윗길에서 떨어져 서쪽 홀을 가로막은 궁륭 한 칸. 등을 밟고 넘는다: x와 높이.
pub const FALLEN: [[f32; 2]; 5] = [[8.0, 0.0], [10.5, 1.0], [13.0, 1.4], [15.5, 1.0], [18.0, 0.0]];
/// 거꾸로 선 문루의 x와, 수정 막이 걸린 아치의 반폭과 높이.
pub const HOUSE: f32 = 56.0;
pub const ARCH: [f32; 2] = [2.4, 5.4];

/// `x`(방의 서쪽 끝에서 잰)에서 윗길 가운데의 높이.
pub fn top(x: f32) -> f32 {
    let sag = |t: f32| [0.0, 0.75, 1.0, 0.75, 0.0].windows(2).enumerate().find(|(n, _)| t * 4.0 <= *n as f32 + 1.0).map_or(0.0, |(n, w)| w[0] + (w[1] - w[0]) * (t * 4.0 - n as f32));
    EAVES - VAULTS.iter().find(|([a, b], _)| (*a..=*b).contains(&x)).map_or(0.0, |([a, b], deep)| deep * sag((x - a) / (b - a)))
}

/// 두 자리의 윗면을 잇는 판.
fn span(l: &mut Level, from: Vec3, to: Vec3, wide: f32) {
    let way = to - from;
    let rot = Quat::from_euler(EulerRot::YZX, -way.z.atan2(way.x), way.y.atan2(way.x.hypot(way.z)), 0.0);
    l.blocks.push(Block { center: from.midpoint(to) - rot * Vec3::Y * 0.4, half: Vec3::new(way.length() / 2.0 + 0.1, 0.4, wide), rot, look: Look::Stage });
}

/// 궁륭 한 칸: 가운데 바닥과, 가장자리가 들린 두 어깨.
fn shell(l: &mut Level, from: Vec3, to: Vec3) {
    span(l, from, to, FLOOR);
    let long = (to - from).length() / 2.0 + 0.1;
    let pitch = Quat::from_rotation_z((to.y - from.y).atan2(to.x - from.x));
    for side in [-1.0, 1.0] {
        let rot = pitch * Quat::from_rotation_x(-side * RIB[0]);
        let foot = from.midpoint(to) + pitch * Vec3::Z * side * (FLOOR - 0.1);
        l.blocks.push(Block { center: foot + rot * Vec3::new(0.0, -0.4, side * RIB[1] / 2.0), half: Vec3::new(long, 0.4, RIB[1] / 2.0), rot, look: Look::Stage });
    }
}

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(INVERT + x, y, z);
    let y = EAVES;
    for ([a, b], deep) in VAULTS {
        let cuts: Vec<f32> = if deep == 0.0 { vec![a, b] } else { (0..=4).map(|n| a + (b - a) * n as f32 / 4.0).collect() };
        for w in cuts.windows(2) {
            // 이어진 자리에서 높이를 재면 옆 궁륭의 것이 나오므로 조금 안쪽에서 잰다.
            shell(l, v(w[0], top(w[0] + 1e-3), 0.0), v(w[1], top(w[1] - 1e-3), 0.0));
        }
    }
    for [a, b] in CHASMS {
        l.wall(v(a - 0.6, y - SUNK - 0.7, -6.0), v(b + 0.6, y - SUNK, 6.0), Look::Stage);
        l.bramble([INVERT + a, INVERT + b], [-6.0, 6.0], y - SUNK);
        for x in [a - 0.6, b] {
            // 궁륭은 끝에서부터 가라앉으므로, 옆벽도 그 밑에 숨어야 걷는 발에 걸리지 않는다.
            l.wall(v(x, y - SUNK, -6.0), v(x + 0.6, top(x).min(top(x + 0.6)) - 0.05, 6.0), Look::Stage);
        }
    }
    // 바깥. 윗길은 좁고, 첨탑 밑은 구덩이까지 넓다.
    for side in [-1.0f32, 1.0] {
        let mut flank = |a: f32, b: f32, low: f32, high: f32, z: f32| {
            let (p, q) = (side * z, side * (z + 1.0));
            unseen(l, v(a, low, p.min(q)), v(b, high, p.max(q)));
        };
        flank(-1.0, 137.0, 15.4, SKY, 6.0);
        flank(-1.0, 34.0, PIT, 15.4, 6.0);
        flank(34.0, 122.0, PIT, 15.4, HOLLOW);
        flank(122.0, 137.0, PIT, 15.4, 6.0);
        for x in [33.0, 122.0] {
            unseen(l, v(x, PIT, (side * 6.0).min(side * HOLLOW)), v(x + 1.0, 15.4, (side * 6.0).max(side * HOLLOW)));
        }
        unseen(l, v(33.0, 15.4, (side * 6.0).min(side * HOLLOW)), v(123.0, 16.0, (side * 6.0).max(side * HOLLOW)));
    }
    unseen(l, v(-1.0, PIT, -6.0), v(0.0, SKY, 6.0));
    // 두 문이 난 서쪽의 벽. 위는 뒤집힌 회랑이고 밑은 서쪽 홀이다.
    l.wall(v(0.0, y, -6.6), v(14.0, y + 7.5, -6.0), Look::Stage);
    l.wall(v(0.0, 0.0, -6.6), v(33.0, 14.0, -6.0), Look::Stage);
    drum::build(l, drum::AXIS.with_y(0.0), SPIN);
    for x in [47.5, 56.0] {
        hook(l, v(x, y + 6.2, 0.0), None);
    }
    l.mover(v(80.0, y, -3.4), v(80.0, y, 3.4), Vec2::splat(4.6), 5.0, 0.0);
    // 창살 너머의 종. 문 위의 창으로 방울만 지난다.
    let gate = l.wall(v(99.6, y, -6.0), v(100.4, y + 3.0, 6.0), Look::Gate(WINDOW));
    slide(l, WINDOW, gate, Vec3::NEG_Y * 3.2, true);
    l.wall(v(99.8, y + 3.0, -6.0), v(100.2, y + 6.6, 6.0), Look::Barrier);
    l.wall(v(99.6, y + 6.6, -6.0), v(100.4, 36.0, 6.0), Look::Stage);
    unseen(l, v(99.6, 36.0, -6.0), v(100.4, SKY, 6.0));
    l.switches.push(bell(WINDOW, v(103.0, y + 4.4, 0.0), None));

    // 아랫길
    for ([a, b], wide) in PADS {
        l.wall(v(a, -1.2, -wide), v(b, 0.0, wide), Look::Stage);
    }
    for w in FALLEN.windows(2) {
        shell(l, v(w[0][0], w[0][1], 0.0), v(w[1][0], w[1][1], 0.0));
    }
    for bend in BENDS {
        for w in bend.windows(2) {
            span(l, v(w[0].x, w[0].y, w[0].z), v(w[1].x, w[1].y, w[1].z), WIDE);
        }
        // 굽이마다 놓인 팔각의 돌판
        for at in &bend[1..bend.len() - 1] {
            for turn in 0..2 {
                l.blocks.push(Block { center: v(at.x, at.y - 0.42, at.z), half: Vec3::new(2.9, 0.4, 2.9), rot: Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_4), look: Look::Stage });
            }
        }
    }
    for (n, (x, floor, z)) in [(113.0, 1.0, 5.0), (104.5, 2.0, 5.0), (97.0, 1.0, -3.6)].into_iter().enumerate() {
        stone(l, v(x, 14.6, z), floor, n as u32 * 66);
    }
    l.mover(v(86.0, 0.0, 1.6), v(76.0, 0.0, 1.6), Vec2::splat(4.4), 6.0, 0.0);
    // 거꾸로 선 문루가 길을 온통 막고, 뾰족한 아치에 수정 막이 걸려 있다.
    let [wide, high] = ARCH;
    for (low, top) in [([PIT, -HOLLOW], [15.4, -wide]), ([PIT, wide], [15.4, HOLLOW]), ([high, -wide], [15.4, wide])] {
        l.wall(v(HOUSE - 0.7, low[0], low[1]), v(HOUSE + 0.7, top[0], top[1]), Look::Stage);
    }
    curtain(l, v(HOUSE, 0.0, 0.0), Vec3::X, [wide * 2.0, high]);
    blade(l, v(66.0, 0.9, -5.0), v(66.0, 0.9, 5.0), 3.6, 0.0, 1.0);
    blade(l, v(27.0, 0.9, -5.0), v(27.0, 0.9, 5.0), 3.6, 0.5, 1.0);
    // 벽 앞에 혼자 놓인 동전들이 숨은 가게를 가리킨다.
    l.hidden_shop(v(21.0, 0.0, -4.9), &[(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Basket, 15), (Ware::Cake, 30)]);
    coins(l, v(21.0, 0.7, -0.6), Vec3::NEG_Z * 1.2, 3);

    l.add_enemy(EnemyKind::Spiky, v(67.0, top(67.0) + 0.6, 0.0), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(93.0, y + 0.6, 0.0), Vec3::Z);
    l.add_enemy(EnemyKind::Chaser, v(70.0, 0.6, 0.0), Vec3::Z);
    for (at, big) in [(v(37.0, y + 0.8, -3.0), false), (v(110.0, y + 0.4, 2.6), true), (v(123.0, 0.8, 4.0), true), (v(52.5, 0.8, 4.0), false), (v(13.0, 2.2, 3.0), true)] {
        l.add_fruit(at, big);
    }
    coins(l, v(15.8, y + 1.0, 0.0), Vec3::X * 16.0, 2);
    coins(l, v(47.5, y + 4.4, 0.0), Vec3::X * 4.2, 3);
    coins(l, v(139.0, 18.0, 0.0), Vec3::NEG_Y * 3.0, 3);
    coins(l, v(142.0, 0.7, 0.0), Vec3::X * 2.0, 4);
    for n in 0..3 {
        coins(l, v(110.8 - n as f32 * 2.2, 2.1 + n as f32 * 0.25, 5.0), Vec3::ZERO, 1);
    }
    l.floor_mut().camps.extend([v(11.0, y, 2.0), v(62.0, top(62.0), 2.0), v(120.0, top(120.0), 2.0), v(124.0, 0.0, 3.0), v(60.0, 0.0, 3.0)]);
    cameras(l);
    l.casting(3);
}

fn cameras(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(INVERT + x, y, z);
    let line = |way: Vec3, shot: Shot| View::Chase { way: Way::Line(way.normalize()), shot };
    // 들어서면 기운 화면이 걷는 동안 바로 선다. 머리 위에 붙은 바닥과 긴 의자까지 한 화면에 들도록 낮은 데서 올려다본다.
    let over = Shot { back: 13.0, up: 2.4, ahead: 3.0, aim: 4.0, lens: 66.0, solid: true };
    l.zone(v(-1.0, 14.0, -7.0), v(38.0, SKY, 7.0), line(Vec3::new(1.0, 0.0, -0.75), over));
    // 고리로 건너는 골은 남쪽에서 통째로 보인다. 동쪽 끝에서는 뛰어내릴 문을 본다.
    l.zone(v(38.0, 14.0, -7.0), v(62.5, SKY, 7.0), line(Vec3::new(0.45, 0.0, -1.0), Shot { back: 17.0, up: 4.0, ahead: 5.0, aim: 3.0, lens: 62.0, solid: false }));
    l.zone(v(62.5, 14.0, -7.0), v(136.0, SKY, 7.0), line(Vec3::X, Shot { back: 11.5, up: 2.6, aim: 3.6, lens: 66.0, ..BEHIND }));
    // 구르는 방은 방 안에서 동쪽 창을 보고 따라간다. 벽 앞에서는 다가가고 올라가 창살 밖으로 나가지 않는다.
    let inside = Shot { back: 12.0, up: 5.5, ahead: 5.0, aim: 1.5, lens: 72.0, solid: true };
    l.zone(v(136.0, -8.0, -20.0), v(168.0, 34.0, 20.0), line(Vec3::X, inside));
    // 돌아오는 길은 낮은 데서 굽이를 따라 돌며, 매달린 성이 머리 위로 지나간다.
    let beneath = Shot { back: 12.0, up: 3.6, aim: 3.8, lens: 68.0, ..BEHIND };
    let path = [v(137.0, 0.0, 0.0), v(119.0, 0.0, 1.0), v(108.0, 0.0, 4.6), v(95.0, 0.0, -2.4), v(86.0, 0.0, 0.0), v(50.0, 0.0, -1.5), v(34.0, 0.0, -1.0), v(4.0, 0.0, 0.0)];
    l.zone(v(-1.0, -20.0, -13.0), v(136.0, 15.4, 13.0), View::Chase { way: Way::Path(path), shot: beneath });
    // 거꾸로 선 채로 들어와 바로 선다.
    l.floor_mut().reveals.push((3, View::Fixed(Pose { lens: 74.0, ..Pose::new(v(1.5, 25.6, 4.4), v(30.0, 28.0, -1.0)) })));
    l.beat(WINDOW, 0, View::behind(Vec3::X));
}

/// 천장을 걷기 시작하는 동안 화면이 기울어 있다가 바로 선다.
pub(super) fn step(w: &mut World) {
    if w.room() != Some(3) {
        return;
    }
    let bank = w.players.each_ref().map(|p| p.as_ref().filter(|p| p.pos.y > 14.0 && p.pos.x < INVERT + 60.0).map_or(0.0, |p| 0.2 * (1.0 - (p.pos.x - INVERT - 5.0) / 14.0).clamp(0.0, 1.0)));
    w.level.floor_mut().bank = bank;
    // 방이 구르기 시작하면 그 안에 세운 것들이 무너진다.
    if w.level.floor.as_ref().and_then(|f| f.drum.as_ref()).is_some_and(|d| d.ticks > 0) {
        w.level.floor_mut().spells.crumble();
    }
}

impl super::bot::Heart<'_> {
    pub(super) fn invert(&self) -> crate::Input {
        let (feet, side) = (self.b.feet(), self.lane());
        let v = |x: f32, y: f32, z: f32| Vec3::new(INVERT + x, y, z);
        let (x, y) = (feet.x - INVERT, feet.y);
        let go = |x: f32, y: f32| self.b.go(INVERT + x, y, side);
        if x > 136.8 {
            return self.drum();
        }
        if y > 14.0 {
            // 골에 빠졌으면 앞의 턱으로 뛰어오른다.
            let sunk = y < EAVES - 3.0 && self.b.p.ground.is_some();
            return match x {
                _ if sunk => self.leap(v([17.5, 33.5, 60.0, 86.0].into_iter().find(|&e| e > x).unwrap_or(86.0) + 1.5, EAVES, side)),
                ..38.0 => go(39.0, EAVES),
                ..60.4 => self.leap(v(62.0, top(62.0), side)),
                ..72.0 => go(73.0, EAVES),
                ..86.4 => self.leap(v(88.0, EAVES, side)),
                ..100.0 if !self.open(WINDOW) => self.ring_bell(v(94.0, EAVES, side), v(103.0, EAVES + 4.4, 0.0)),
                _ => go(x + 6.0, EAVES),
            };
        }
        // 굽이를 차례로 따라간다. 다음 굽이에 가까우면 그다음을 본다.
        let along = |bend: &[Vec3]| {
            let to = bend.windows(2).find(|w| x > w[1].x + 1.4).map_or(bend[bend.len() - 1], |w| {
                // 판의 가운데 줄을 벗어나지 않게 조금 앞의 줄 위를 본다.
                let t = ((w[0].x - x + 2.6) / (w[0].x - w[1].x)).clamp(0.0, 1.0);
                w[0].lerp(w[1], t)
            });
            self.b.go(INVERT + to.x, to.y, to.z + side * 0.5)
        };
        match x {
            122.0.. => self.b.go(INVERT + (x - 4.0).max(120.0), 0.0, side * 0.5),
            91.6.. => along(BENDS[0]),
            89.6.. => go(89.0, 0.0),
            74.5.. => self.leap(v(72.4, 0.0, side)),
            // 문루의 아치를 똑바로 지난다.
            51.6.. => go(x - 4.0, 0.0),
            35.4.. => along(BENDS[1]),
            10.0.. => go(x - 4.0, 0.0),
            _ => self.b.go(INVERT + 6.0, 0.0, -3.2),
        }
    }
}
