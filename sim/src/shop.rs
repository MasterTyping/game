//! 숨은 상점과, 문으로 장면을 바꾸는 연출. 상점은 바깥 층과 따로 있는 방이고, 그동안 바깥은 멈춘 채 남아 있다.

use glam::{Quat, Vec3};

use crate::camera::View;
use crate::castle::{Door, Floor, Good, Place, Wind};
use crate::cinema::{GRACE, pressed};
use crate::chat::{CHAT_REACH, Folk};
use crate::level::{Block, Level, Look};
use crate::rpg::{Event, Party, Ware};
use crate::story::{Scene, Speaker};
use crate::works::Deed;
use crate::{Camera, DT, Input, Player, RADIUS, Special, State, World};

/// 어두워지기 시작하고, 다 어두워지고, 장면이 바뀌고, 어둠 속의 문이 열리기 시작하고, 그 문을 다 지나고, 화면이 자리를 잡아 놓아주는 틱.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Beats {
    pub dim: u32,
    pub shut: u32,
    pub swap: u32,
    pub open: u32,
    pub clear: u32,
    pub done: u32,
}

/// 층을 옮길 때와, 상점을 드나들 때. 문이 다 드러나 멎은 뒤에 장면을 바꿔 새 층을 만드느라 멈칫해도 보이지 않는다.
pub(crate) const GRAND: Beats = Beats { dim: 34, shut: 60, swap: 90, open: 134, clear: 206, done: 236 };
const LIGHT: Beats = Beats { dim: 28, shut: 48, swap: 56, open: 74, clear: 132, done: 156 };
/// 자주 드나드는 방 문은 짧다.
pub(crate) const ROOM: Beats = Beats { dim: 24, shut: 38, swap: 42, open: 52, clear: 102, done: 126 };
/// 문으로 걸어 들어가는 가장 빠른 빠르기와, 함께 걷는 거리.
const STROLL: f32 = 4.5;
pub(crate) const NEAR: f32 = 7.0;
/// 문턱에서 멎는 자리와, 나란히 지나는 폭의 반. 문짝 사이는 2.4m다.
const SILL: f32 = 0.7;
const ASIDE: f32 = 0.55;
/// 새 방의 문턱에서 걸어 나오는 거리.
const EMERGE: f32 = 1.3;
/// 바깥으로 돌아온 뒤 다치지 않는 틱.
const SAFE: u32 = 90;

/// 가게 하나. 누구의 가게인지에 따라 방과 주인과 놀이가 다르다.
pub struct Shop {
    /// 이 가게의 문이 있는 층. 표에 없는 층은 첫 줄의 가게로 들어간다.
    keep: Place,
    pub name: &'static str,
    who: Speaker,
    /// 주인이 선 자리와 나가는 문.
    stand: Vec3,
    exit: Vec3,
    /// 방 전체가 담기는 화면과, 처음 들어섰을 때 거기까지 오는 화면.
    view: View,
    entry: Option<View>,
    goods: [Vec3; 4],
    /// 놀이로 이 값까지의 물건 하나를 거저 얻는다.
    pub gift: Option<u32>,
    trick: Option<Trick>,
    build: fn(&mut Level),
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// 달래의 우물 한가운데.
pub const WELL: Vec3 = v(10.0, 0.0, 0.0);
/// 우물방의 가운데에서 여덟 벽까지의 거리와, 벽 하나의 반.
pub const WELL_WIDE: f32 = 6.5;
const SIDE: f32 = 2.7;
/// 우물 속을 곧게 내려다보던 눈이 남쪽 벽 너머로 물러나 앉는다. 남동쪽과 남서쪽 벽의 안쪽에 있어야 그 벽이 보인다.
const WELL_EYE: [Vec3; 2] = [v(10.0, 8.6, 1.4), v(10.0, 7.5, 7.9)];
const WELL_LOOK: [Vec3; 2] = [v(10.0, -6.0, 0.0), v(10.0, 0.6, -1.7)];

/// 모리의 주사위 판 한가운데. 바닥이 둘레보다 `SUNK`만큼 꺼졌고, 네모의 반은 `PIT_WIDE`다.
pub const PIT: Vec3 = v(14.2, 0.0, 0.6);
const PIT_WIDE: f32 = 2.1;
const SUNK: f32 = 0.45;
/// 판 바닥에 낮게 앉아 주사위를 올려다보던 눈이 물러나 지하실을 다 담는다.
const CELLAR_EYE: [Vec3; 2] = [v(12.4, 1.1, 5.4), v(10.4, 7.5, 13.2)];
const CELLAR_LOOK: [Vec3; 2] = [v(14.4, 1.3, -0.4), v(10.4, 1.4, -2.2)];

/// 한결의 홀이 좁아지는 모습. 남북으로 뻗은 축에서 옆벽까지의 거리는 북쪽 끝 `NORTH`에서 `NARROW`이고, 1m 남쪽으로 올 때마다 `FLARE`만큼 넓어진다.
pub const AXIS: f32 = 10.0;
pub const NORTH: f32 = -7.0;
pub const NARROW: f32 = 4.2;
pub const FLARE: f32 = 0.4;
/// 태엽 기둥이 선 자리와, 열쇠를 잡을 수 있는 고리의 반지름.
pub const KEYS: Vec3 = v(10.0, 0.0, 0.2);
pub const KEY_REACH: f32 = 2.3;
/// 문 위에 걸린 값의 문자판.
pub const DIAL: Vec3 = v(10.0, 7.85, -6.4);
/// 문자판 앞에 붙어 있던 눈이 물러나며 홀이 접은 풀무처럼 늘어난다.
const HALL_EYE: [Vec3; 2] = [v(10.0, 6.8, -0.6), v(10.0, 7.0, 13.7)];
const HALL_LOOK: [Vec3; 2] = [DIAL, v(10.0, 3.1, -4.0)];

static SHOPS: &[Shop] = &[
    Shop {
        keep: Place::Hub,
        name: "모리의 상점",
        who: Speaker::Keeper,
        stand: v(7.2, 0.0, -0.6),
        exit: v(3.4, 0.0, -1.0),
        view: View::fixed(CELLAR_EYE[1], CELLAR_LOOK[1]),
        entry: Some(View::glide(CELLAR_EYE, CELLAR_LOOK)),
        goods: [v(18.3, 0.5, -2.9), v(15.9, 0.5, -4.9), v(13.4, 0.5, -5.2), v(10.9, 0.5, -4.9)],
        gift: None,
        trick: Some(Trick::NEW),
        build: cellar,
    },
    Shop {
        keep: Place::Garden,
        name: "달래의 바람 가게",
        who: Speaker::Peddler(Place::Garden),
        stand: v(14.4, 0.0, -2.9),
        exit: v(10.0, 0.0, -4.9),
        view: View::fixed(WELL_EYE[1], WELL_LOOK[1]),
        entry: Some(View::glide(WELL_EYE, WELL_LOOK)),
        goods: [v(4.8, 0.5, 1.7), v(4.7, 0.5, -2.3), v(7.0, 0.5, -4.3), v(15.2, 0.5, 1.8)],
        gift: Some(8),
        trick: Some(Trick::NEW),
        build: well,
    },
    Shop {
        keep: Place::Clock,
        name: "한결의 태엽 가게",
        who: Speaker::Peddler(Place::Clock),
        stand: v(13.9, 0.0, -3.3),
        exit: v(10.0, 0.0, -5.4),
        view: View::fixed(HALL_EYE[1], HALL_LOOK[1]),
        entry: Some(View::glide(HALL_EYE, HALL_LOOK)),
        goods: [v(4.7, 0.5, 0.1), v(3.7, 0.5, 2.7), v(15.3, 0.5, 0.1), v(16.3, 0.5, 2.7)],
        gift: None,
        trick: Some(Trick::NEW),
        build: narrows,
    },
];

pub fn row(keep: Place) -> &'static Shop {
    SHOPS.iter().find(|s| s.keep == keep).unwrap_or(&SHOPS[0])
}

/// 이 물건의 값. 값표와 안내와 실제로 받는 돈이 모두 이 값이다. 놀이로 딴 물건은 거저다. 가게마다의 깎아 주는 셈은 여기에 더한다.
pub(crate) fn price(floor: &Floor, good: &Good, party: &Party) -> u32 {
    let won = row(floor.keep).gift.is_some_and(|most| good.price <= most) && party.deals.contains(&(floor.keep, false));
    // 깎은 값은 1닢 밑으로 내려가지 않는다.
    let off = floor.trick.map_or(0, |t| t.off);
    if won { 0 } else { (good.price * (100 - off)).div_ceil(100).max(1) }
}

/// 상 속에도, 주인 속에도 서지 않는다.
fn furnish(l: &mut Level, keep: Place) {
    for at in row(keep).goods {
        l.wall(at - v(0.75, 0.5, 0.6), at + v(0.75, 0.4, 0.6), Look::Unseen);
    }
    let stand = row(keep).stand;
    l.wall(stand - v(0.7, 0.0, 0.7), stand + v(0.7, 3.0, 0.7), Look::Unseen);
}

/// ㄱ자로 꺾인 지하실. 서쪽 칸에 문과 모리가, 꺾인 동쪽 칸에 주사위 판과 물건이 있다. 보이는 바닥과 벽은 그림이 세운다.
fn cellar(l: &mut Level) {
    let (west, east, north, south) = (PIT.x - PIT_WIDE, PIT.x + PIT_WIDE, PIT.z - PIT_WIDE, PIT.z + PIT_WIDE);
    let floors = [([-0.5, 9.0], [-2.6, 6.0]), ([9.0, 20.5], [-8.0, north]), ([9.0, 20.5], [south, 6.0]), ([9.0, west], [north, south]), ([east, 20.5], [north, south])];
    for ([w, e], [n, s]) in floors {
        l.wall(v(w, -1.4, n), v(e, 0.0, s), Look::Floor);
    }
    l.wall(v(west, -1.4, north), v(east, -SUNK, south), Look::Floor);
    // 벽과, 화면 밑으로 벗어나는 남쪽 끝
    for (w, n, e, s) in [(-1.0, -3.6, 0.0, 6.0), (-1.0, -3.6, 9.0, -2.6), (8.0, -9.0, 9.0, -2.6), (8.0, -9.0, 21.0, -8.0), (20.0, -9.0, 21.0, 6.0), (8.2, -3.4, 9.8, -1.8)] {
        l.wall(v(w, -2.0, n), v(e, 58.0, s), Look::Unseen);
    }
    l.wall(v(-1.0, -2.0, 4.6), v(21.0, 58.0, 6.0), Look::Unseen);
    // 북쪽 벽 앞에 누운 큰 술통
    l.wall(v(9.0, 0.0, -8.0), v(17.0, 2.6, -6.2), Look::Unseen);
    // 북동쪽 모서리는 비스듬히 잘렸다.
    let rot = Quat::from_rotation_y(std::f32::consts::FRAC_PI_4);
    l.blocks.push(Block { center: v(18.25, 28.0, -6.25) + v(0.36, 0.0, -0.36), half: v(0.5, 30.0, 2.6), rot, look: Look::Unseen });
    l.blocks.push(Block { center: die(&Dice::NEW).0, half: Vec3::splat(DIE), rot: Quat::IDENTITY, look: Look::Unseen });
    furnish(l, Place::Hub);
}

/// 북쪽으로 갈수록 풀무처럼 좁아지는 홀. 바닥과 벽은 그림이 세운다.
fn narrows(l: &mut Level) {
    l.wall(v(0.0, -1.4, -8.0), v(20.0, 0.0, 6.0), Look::Floor);
    l.wall(v(0.0, -2.0, -8.0), v(20.0, 58.0, NORTH), Look::Unseen);
    l.wall(v(0.0, -2.0, 4.6), v(20.0, 58.0, 6.0), Look::Unseen);
    let turn = FLARE.atan();
    for side in [-1.0, 1.0] {
        let rot = Quat::from_rotation_y(side * turn);
        let mid = v(AXIS + side * (NARROW + FLARE * 6.0), 28.0, NORTH + 6.0);
        l.blocks.push(Block { center: mid + rot * (Vec3::X * side * 0.5), half: v(0.5, 30.0, 8.0), rot, look: Look::Unseen });
    }
    l.wall(KEYS - v(0.62, 0.0, 0.62), KEYS + v(0.62, 1.3, 0.62), Look::Unseen);
    furnish(l, Place::Clock);
}

/// 마른 우물을 여덟 벽이 두른 방. 보이는 벽은 `hall`의 껍데기가 세운다.
fn well(l: &mut Level) {
    for n in 0..8 {
        let rot = Quat::from_rotation_y(n as f32 * std::f32::consts::FRAC_PI_4);
        let mut block = |at: Vec3, half: Vec3, look: Look| l.blocks.push(Block { center: WELL + rot * at, half, rot, look });
        // 바닥은 우물을 비워 두고 두른다.
        block(v(0.0, -0.45, -(WELL_WIDE + 0.95) / 2.0), v(SIDE, 0.45, (WELL_WIDE - 0.95) / 2.0), Look::Floor);
        block(v(0.0, 28.0, -WELL_WIDE - 0.5), v(SIDE + 0.5, 30.0, 0.5), Look::Unseen);
        // 우물의 난간과 쇠살. 올라서도 빠지지 않는다.
        block(v(0.0, 0.36, -0.7), v(0.58, 0.36, 0.7), Look::Unseen);
    }
    // 화면 밑으로 벗어나는 남쪽 끝에는 서지 못한다.
    l.wall(v(3.0, -1.0, 4.9), v(17.0, 58.0, 6.0), Look::Unseen);
    for (_, at) in GALES {
        l.wall(at - v(0.3, 0.0, 0.3), at + v(0.3, 1.1, 0.3), Look::Unseen);
    }
    furnish(l, Place::Garden);
}

/// 단지에 담긴 바람. 성을 띄우던 것은 `Lift`다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gale {
    /// 우물에서 솟아 누구든 띄운다.
    Lift,
    /// 한쪽으로 떠민다.
    Push,
    /// 우물을 감아 돈다.
    Whirl,
    /// 아무것도 움직이지 않는다.
    Hush,
}

/// 단지마다 든 바람과 놓인 자리.
pub const GALES: [(Gale, Vec3); 4] = [(Gale::Lift, v(7.7, 0.0, 1.9)), (Gale::Push, v(12.3, 0.0, -0.4)), (Gale::Whirl, v(7.3, 0.0, -0.6)), (Gale::Hush, v(12.3, 0.0, 1.9))];

/// 가게의 놀이. 저장하지 않으며 나갔다 오면 처음부터다. 가게마다 제 칸만 쓴다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trick {
    /// 달래의 단지에서 나온 바람과 남은 틱. 부는 동안 달래의 곁에서 답한다.
    pub gale: Option<Gale>,
    pub left: u32,
    /// 물건 하나를 살 때 깎아 주는 백분율. 깎아서 사면 0이 된다.
    pub off: u32,
    pub dice: Dice,
    pub hand: Hand,
}

impl Trick {
    const NEW: Self = Self { gale: None, left: 0, off: 0, dice: Dice::NEW, hand: Hand::NEW };
}

/// 모리의 주사위. 두 번까지 던지고 좋은 쪽을 친다. 둘이면 한 번씩, 혼자면 두 번 던진다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dice {
    /// 던진 사람과 나온 수.
    pub throws: [Option<(usize, u32)>; 2],
    /// 마지막으로 던진 뒤의 틱. `ROLL`이면 멎었다.
    pub age: u32,
    /// 구르기 전에 위에 있던 수.
    pub was: u32,
}

impl Dice {
    const NEW: Self = Self { throws: [None; 2], age: ROLL, was: 20 };

    /// 위를 보는, 또는 곧 위를 볼 수.
    pub fn face(&self) -> u32 {
        self.throws.iter().flatten().last().map_or(self.was, |t| t.1)
    }

    pub fn rolling(&self) -> bool {
        self.age < ROLL
    }

    /// `i`가 던질 몫이 남았는지.
    pub fn free(&self, i: usize, solo: bool) -> bool {
        !self.rolling() && self.throws[1].is_none() && (solo || self.throws[0].is_none_or(|t| t.0 != i))
    }
}

/// 한결의 값 바늘.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hand {
    /// 바늘이 내려온 만큼. 0이면 제값, 1이면 바닥이다.
    pub drop: f32,
    /// 돌아가는 두 열쇠. 앞은 재촉하고 뒤는 되돌린다.
    pub keys: [bool; 2],
    /// 두 열쇠를 함께 잡은 틱.
    pub grip: u32,
    /// 덧문이 닫혀 있을 남은 틱.
    pub shut: u32,
    /// 혼자일 때 걸어 둔 짝의 열쇠와, 지난 틱에 그 버튼을 눌렀는지.
    latch: [bool; 2],
    before: bool,
}

impl Hand {
    const NEW: Self = Self { drop: 0.0, keys: [false; 2], grip: 0, shut: 0, latch: [false; 2], before: true };

    /// 지금 바늘이 가리키는 깎인 몫.
    pub fn off(&self) -> u32 {
        (self.drop * DEEPEST).round() as u32
    }
}

/// 주사위가 구르는 틱과, 놓인 주사위의 반. 면까지의 거리다.
pub const ROLL: u32 = 90;
pub const DIE: f32 = 0.6;
/// 바늘이 제값에서 바닥까지 내려오는 틱, 덧문이 닫혀 있는 틱, 바늘이 꽉 물리는 틱.
const FALL: f32 = 240.0;
pub const SHUTTER: u32 = 180;
pub const TIGHT: u32 = 45;
/// 바늘이 바닥에 닿았을 때 깎이는 백분율.
const DEEPEST: f32 = 30.0;

/// 가게의 `Event::Cue` 번호.
pub mod cue {
    pub const THROW: u8 = 0;
    pub const KNOCK: u8 = 1;
    pub const LOW: u8 = 2;
    pub const HIGH: u8 = 3;
    pub const GRAB: u8 = 4;
    pub const TIGHT: u8 = 5;
    pub const SEAL: u8 = 6;
    pub const SLAM: u8 = 7;
}

/// 스무 면의 바깥쪽과, 그 면에 새긴 수의 위쪽. 마주 보는 두 면의 합은 21이다.
pub fn side(n: u32) -> (Vec3, Vec3) {
    const PHI: f32 = 1.618_034;
    const HALF: [u32; 10] = [20, 9, 14, 3, 5, 19, 6, 17, 8, 11];
    let (at, sign) = HALF.iter().position(|&h| h == n).map_or_else(|| (HALF.iter().position(|&h| h == 21 - n).unwrap(), -1.0), |at| (at, 1.0));
    let one = |up: bool| if up { 1.0 } else { -1.0 };
    let out = if at < 4 {
        v(1.0, one(at < 2), one(at % 2 == 0))
    } else {
        let (b, k) = (one(at < 7), (at - 4) % 3);
        [v(0.0, 1.0 / PHI, b * PHI), v(1.0 / PHI, b * PHI, 0.0), v(b * PHI, 0.0, 1.0 / PHI)][k]
    };
    let out = out.normalize() * sign;
    let tips = (0..12).map(|i| {
        let (a, b) = (one(i % 2 == 0), one(i / 2 % 2 == 0));
        [v(0.0, a * PHI, b), v(b, 0.0, a * PHI), v(a * PHI, b, 0.0)][i / 4]
    });
    let tip = tips.max_by(|a, b| a.dot(out).total_cmp(&b.dot(out))).unwrap();
    (out, (tip - out * tip.dot(out)).normalize())
}

/// 수가 위로 오고 글자가 남쪽에서 바로 보이게 놓인 모습.
fn lie(n: u32) -> Quat {
    let (out, up) = side(n);
    let from = glam::Mat3::from_cols(up.cross(out), up, out);
    let to = glam::Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y);
    Quat::from_mat3(&(to * from.transpose())).normalize()
}

/// 지금 주사위가 있는 자리와 돌아간 모습. 튀며 판을 한 바퀴 돌고 가운데로 돌아와 멎는다.
pub fn die(dice: &Dice) -> (Vec3, Quat) {
    let s = (dice.age as f32 / ROLL as f32).min(1.0);
    let rest = PIT + Vec3::Y * (DIE - SUNK);
    let swing = dice.face() as f32 * 1.3 + 2.6 * s;
    let out = v(swing.cos(), 0.0, swing.sin());
    let hop = (std::f32::consts::PI * 4.0 * s).sin().abs() * 1.9 * (1.0 - s).powf(1.4);
    let spin = Quat::from_axis_angle(out.cross(Vec3::NEG_Y), std::f32::consts::TAU * 2.0 * (1.0 - s).powi(2));
    let near = s * s * (3.0 - 2.0 * s);
    (rest + out * 1.2 * (std::f32::consts::PI * s).sin() + Vec3::Y * hop, spin * lie(dice.was).slerp(lie(dice.face()), near))
}

/// `n`번째로 던져 나올 수. 되찾은 층과 가진 물건으로 정해지므로 나갔다 와도 그대로고, 둘 가운데 하나는 반드시 10이 넘는다.
fn roll(party: &Party, n: usize) -> u32 {
    let seed = (party.cleared.len() * 31 + party.wares.len() * 7 + party.weapons.len()) as u32;
    let cast = |n: usize| (seed * 2 + n as u32 + 1).wrapping_mul(2_654_435_761).rotate_left(11).wrapping_mul(0x9E37_79B1) >> 16;
    let face = |n: usize| cast(n) % 20 + 1;
    if n == 1 && face(0) < 10 && face(1) < 10 { face(1) + 10 } else { face(n) }
}

/// 나온 수로 깎아 주는 백분율.
fn haggled(face: u32) -> u32 {
    match face {
        20 => 40,
        10.. => 20,
        _ => 0,
    }
}

/// 바람이 부는 틱. 혼자면 단지를 열고 달래에게까지 가야 하므로 두 배다.
pub const BLOW: u32 = 180;
/// 떠미는 바람과 감아 도는 바람의 빠르기. 달리는 것보다 느려 어디로든 갈 수 있다.
const DRIFT: f32 = 4.0;
pub const DRIFT_WAY: Vec3 = v(-0.96, 0.0, 0.28);
const JAR_REACH: f32 = 1.5;

/// 가게 안. 화면 하나에 다 들어온다.
pub(crate) fn level(keep: Place, wares: &[(Ware, u32)]) -> Level {
    let mut l = Level::rooms(Place::Shop, &[[0.0, 20.0]], 18.0);
    let shop = row(keep);
    (shop.build)(&mut l);
    l.zone(v(-1.0, -5.0, -8.0), v(21.0, 60.0, 8.0), shop.view);
    let goods = wares.iter().zip(shop.goods).map(|(&(ware, price), pos)| Good { ware, pos, price }).collect();
    let floor = l.floor_mut();
    floor.shared.push((0, shop.view));
    floor.reveals.extend(shop.entry.map(|view| (0, view)));
    *floor = Floor { keep: shop.keep, trick: shop.trick, goods, doors: vec![Door { to: Place::Shop, pos: shop.exit, hidden: None }], folks: vec![Folk { who: shop.who, pos: shop.stand }], ..floor.clone() };
    l
}

/// 문을 지나 가는 곳.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Way {
    /// 같은 층의 방 문과 나갈 쪽.
    Passage(usize, usize),
    Floor(Place),
    Shop,
    Back,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Fade {
    ticks: u32,
    pub(crate) way: Way,
    /// 두드린 문의 자리와 나오는 쪽.
    door: Vec3,
    out: Vec3,
    /// 버튼을 새로 눌러 서두른다.
    hurry: bool,
}

/// 멈춘 채 기다리는 바깥.
pub(crate) struct Outside {
    pub(crate) level: Level,
    /// 각자 돌아갈 자리와 바라보던 쪽.
    spots: [Option<(Vec3, Vec3)>; 2],
    tick: u32,
    entered: u32,
    ways: Vec<bool>,
}

/// 문을 지나는 동안 화면을 덮는 어둠과 그 속의 문.
#[derive(Clone, Copy, Debug)]
pub struct Curtain {
    pub ticks: u32,
    /// 지난 틱의 `ticks`. 서두르면 한 번에 두 틱을 간다.
    pub before: u32,
    pub beats: Beats,
    /// 가는 곳.
    pub to: Place,
    /// 같은 층의 다른 방으로 간다.
    pub room: bool,
}

impl Curtain {
    /// 화면을 다 덮었다.
    pub fn covers(&self) -> bool {
        (self.beats.shut..=self.beats.open).contains(&self.ticks)
    }
}

impl Way {
    fn beats(self) -> Beats {
        match self {
            Way::Passage(..) => ROOM,
            Way::Floor(_) => GRAND,
            Way::Shop | Way::Back => LIGHT,
        }
    }
}

impl World {
    pub(crate) fn go(&mut self, way: Way, door: Vec3, out: Vec3) {
        if self.fade.is_none() {
            self.fade = Some(Fade { ticks: 0, way, door, out, hurry: false });
            let take = self.walk_in(door, out, way.beats().shut);
            self.film(take);
        }
    }

    /// 어둠 속의 문이 열리며 지금 층이 나오게 한다. 시작 화면이 다 어두워진 다음에 쓴다.
    pub fn unveil(&mut self) {
        self.fade = Some(Fade { ticks: GRAND.swap, way: Way::Floor(self.place()), door: Vec3::INFINITY, out: Vec3::Z, hurry: false });
        self.cut_cameras();
        self.settle();
        self.arrive(GRAND);
    }

    /// 확인용. 문 앞에 서지 않고 다른 장면으로 떠난다. 지금 있는 곳을 적으면 `door`번 방 문으로 들어간다.
    pub fn depart(&mut self, to: Place, door: usize) {
        let way = match to {
            Place::Shop if self.place() == Place::Shop => Way::Back,
            Place::Shop => Way::Shop,
            _ if to == self.place() => Way::Passage(door, 1),
            _ => Way::Floor(to),
        };
        self.go(way, Vec3::INFINITY, Vec3::Z);
    }

    /// 문을 지나는 중이면 `true`. 화면이 다 가려졌을 때 옮긴다.
    pub(crate) fn step_fade(&mut self, inputs: [Input; 2]) -> bool {
        let Some(Fade { ticks: before, way, door, out, hurry }) = self.fade else { return false };
        let beats = way.beats();
        let hurry = hurry || before > GRACE && pressed(&self.players, inputs);
        let ticks = before + if hurry { 2 } else { 1 };
        // 서둘러도 장면을 바꾸는 틱은 건너뛰지 않는다.
        let ticks = if before < beats.swap { ticks.min(beats.swap) } else { ticks };
        self.fade = Some(Fade { ticks, way, door, out, hurry });
        self.hold(inputs);
        self.roll(ticks - before);
        if ticks <= beats.shut {
            self.stroll(door, out, beats.shut + 1 - ticks);
        }
        if ticks == beats.swap {
            let paused = self.menu;
            match way {
                Way::Passage(door, side) => self.pass(door, side),
                Way::Floor(place) if place == Place::Rooms || self.place() == Place::Rooms && place == Place::Garden => self.cross(place),
                Way::Floor(place) => self.enter(place),
                Way::Shop => self.go_in(door),
                Way::Back => self.go_out(),
            }
            // 새 층을 열면 하던 전환과 그사이 창을 떠나 멈춘 것이 지워진다. 새로 선 사람에게도 누르고 있던 버튼을 알린다.
            self.menu = paused;
            self.fade = Some(Fade { ticks, way, door, out, hurry });
            self.hold(inputs);
            self.settle();
        }
        // 그림이 새 자리의 소품을 세운 다음 틱에 눈의 자리를 고른다. 아직 어둡다.
        if before == beats.swap {
            self.arrive(beats);
        }
        if ticks > beats.swap && !matches!(way, Way::Floor(_)) {
            self.emerge(1.0 - ((ticks as f32 - beats.open as f32) / (beats.clear - beats.open) as f32).clamp(0.0, 1.0));
        }
        if ticks >= beats.done {
            self.fade = None;
        }
        true
    }

    /// 새 자리의 문에서 나와 놀던 화면으로 물러나는 컷을 건다.
    fn arrive(&mut self, beats: Beats) {
        let late = beats.open - beats.swap + 8;
        let take = self.walk_out(late, beats.done - beats.swap - late);
        self.film(take);
    }

    /// 새 자리에 조금 떠서 선 사람을 땅에 내려놓는다. 멈춘 동안 비추므로 떨어지는 모습으로 굳으면 안 된다.
    fn settle(&mut self) {
        for p in self.players.iter_mut().flatten().filter(|p| p.active()) {
            let Some(ground) = self.level.ground_below(p.pos).filter(|g| g.dist < 2.0) else { continue };
            p.pos.y += RADIUS - ground.dist;
            (p.prev_pos, p.vel, p.ground) = (p.pos, Vec3::ZERO, Some(ground.normal));
        }
    }

    /// 문턱에서 제자리까지 걸어 나온다. `left`는 남은 길의 비율이다. 상점 문에서 멀리 있던 사람은 그대로 선다.
    fn emerge(&mut self, left: f32) {
        let floor = self.level.floor.as_ref();
        let ends: Vec<Vec3> = floor.iter().flat_map(|f| f.passages.iter().flat_map(|d| d.ends.map(|e| e.0)).chain(f.doors.iter().map(|d| d.pos))).collect();
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && ends.iter().any(|e| e.distance(p.safe) < 2.5)) {
            p.prev_pos = p.pos;
            p.pos = p.safe - p.facing * EMERGE * left;
            p.ground = Some(Vec3::Y);
            p.vel = if left > 0.0 { p.facing * 2.0 } else { Vec3::ZERO };
        }
    }

    /// 문 가까이 있는 사람은 `left`틱 동안 문으로 걸어 들어간다.
    fn stroll(&mut self, door: Vec3, out: Vec3, left: u32) {
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_some()) {
            let across = out.cross(Vec3::Y);
            let sill = door - out * SILL + across * (p.pos - door).dot(across).clamp(-ASIDE, ASIDE);
            let way = (sill - p.pos).with_y(0.0);
            p.prev_pos = p.pos;
            if way.length() < 0.05 || way.length() > NEAR || (door.y - p.pos.y).abs() > 1.5 {
                p.vel = Vec3::ZERO;
                continue;
            }
            p.facing = way.normalize();
            p.vel = p.facing * (way.length() / (left as f32 * DT)).min(STROLL);
            p.pos += (p.vel * DT).clamp_length_max(way.length());
        }
        // 들고 있던 상자도 함께 간다.
        if let Some(p) = self.players.iter().flatten().find(|p| p.special == Special::Strength && p.active()) {
            for c in self.level.crates.iter_mut().filter(|c| c.held) {
                (c.prev_pos, c.pos) = (c.pos, p.pos + Vec3::Y * 1.3);
            }
        }
    }

    /// 문으로 걸어 들어가거나 나오는 중인지. 규칙은 멈췄지만 몸은 움직인다.
    pub fn strolling(&self) -> bool {
        self.fade.is_some_and(|f| f.ticks <= f.way.beats().shut || f.ticks > f.way.beats().swap)
    }

    /// 문을 지나는 중이면 화면을 덮은 것. 같은 층의 방 문도 들어간다.
    pub fn curtain(&self) -> Option<Curtain> {
        let Fade { ticks, way, hurry, .. } = self.fade?;
        let beats = way.beats();
        let to = match way {
            Way::Passage(..) => self.place(),
            Way::Floor(place) => place,
            Way::Back => self.main_level().floor.as_ref()?.place,
            _ => Place::Shop,
        };
        Some(Curtain { ticks, before: ticks.saturating_sub(if hurry { 2 } else { 1 }), beats, to, room: matches!(way, Way::Passage(..)) })
    }

    fn go_in(&mut self, door: Vec3) {
        let (keep, wares) = self.level.floor.as_ref().map_or((Place::Hub, vec![]), |f| (f.place, f.wares.clone()));
        self.level.crates.iter_mut().for_each(|c| c.held = false);
        // 문으로 걸어 들어온 사람은 나올 때 그 문 앞에 선다.
        let spots = std::array::from_fn(|i| {
            let p = self.players[i].as_ref()?;
            let front = door + Vec3::new([-0.9, 0.9][i], RADIUS, 1.2);
            Some(if !p.active() { (p.safe, p.facing) } else if p.pos.distance(door) < 1.5 { (front, Vec3::Z) } else { (p.pos, p.facing) })
        });
        let level = std::mem::replace(&mut self.level, level(keep, &wares));
        self.outside = Some(Outside { level, spots, tick: self.tick, entered: self.entered, ways: std::mem::take(&mut self.ways) });
        self.clean();
        let floor = self.level.floor_mut();
        // 주인과 인사한 뒤에는 방을 다시 둘러보이지 않는다.
        floor.visited[0] = [Scene::Meet(floor.keep), Scene::Late(floor.keep)].iter().any(|s| self.told.contains(s));
        let exit = floor.doors[0].pos;
        for (p, side) in self.players.iter_mut().zip([-0.9, 0.9]) {
            if let Some(p) = p {
                p.seat(exit + Vec3::new(side, RADIUS, 1.6), Vec3::Z);
            }
        }
        self.reset_cameras();
    }

    fn go_out(&mut self) {
        let Some(outside) = self.outside.take() else { return };
        (self.level, self.tick, self.entered, self.ways) = (outside.level, outside.tick, outside.entered, outside.ways);
        self.clean();
        let mut new = vec![];
        for (i, spot) in outside.spots.into_iter().enumerate() {
            match (&mut self.players[i], spot) {
                (Some(p), Some((at, facing))) => {
                    p.seat(at, facing);
                    p.invulnerable = SAFE;
                }
                // 상점에서 들어온 사람은 바깥에 자리가 없다.
                (Some(_), None) => new.push(i),
                _ => {}
            }
        }
        new.iter().for_each(|&i| self.players[i] = None);
        new.into_iter().for_each(|i| self.join(i));
        self.reset_cameras();
    }

    /// 떠나온 곳의 방울과 알림을 지운다.
    fn clean(&mut self) {
        self.shots.clear();
        self.notices.clear();
        self.cinema.drop_cues();
    }

    fn reset_cameras(&mut self) {
        for i in 0..2 {
            let Some(p) = &self.players[i] else { continue };
            self.cameras[i] = Camera::new(p.pos, self.level.view(self.level.progress(p.pos)));
            self.prev_cameras[i] = self.cameras[i];
        }
        self.cut_cameras();
    }

    /// 확인용. 모두 `at`에 발을 딛고 북쪽을 보고 선다.
    pub fn stand(&mut self, at: Vec3) {
        for (p, side) in self.players.iter_mut().zip([-0.8, 0.8]) {
            if let Some(p) = p {
                p.seat(at + Vec3::new(side, RADIUS, 0.0), Vec3::NEG_Z);
            }
        }
        self.reset_cameras();
    }

    /// 가는 곳의 이름. 상점은 어느 층의 문인지에 따라 다르다.
    pub fn title(&self, to: Place) -> &'static str {
        match &self.level.floor {
            Some(f) if to == Place::Shop => row(if f.place == Place::Shop { f.keep } else { f.place }).name,
            _ => to.name(),
        }
    }

    /// 손이 닿는, 아직 불고 있지 않은 단지.
    pub fn jar(&self, pos: Vec3) -> Option<(Gale, Vec3)> {
        let floor = self.level.floor.as_ref()?;
        let trick = floor.trick.filter(|_| floor.keep == Place::Garden && floor.offer(pos, &self.party).is_none())?;
        let near = |at: Vec3| (at - pos).with_y(0.0).length();
        // 주인이 더 가까우면 말을 건 것이다.
        let free = |at: Vec3| floor.folks.iter().all(|f| near(f.pos) > near(at));
        GALES.into_iter().filter(|&(gale, at)| trick.gale != Some(gale) && near(at) < JAR_REACH && pos.y < 1.5 && free(at)).min_by(|a, b| near(a.1).total_cmp(&near(b.1)))
    }

    /// 지금 부는 바람을 가게 주인에게 답할 수 있는 자리면 그 바람. 맞힌 뒤에는 묻지 않는다.
    pub fn asked(&self, pos: Vec3) -> Option<Gale> {
        let floor = self.level.floor.as_ref()?;
        let gale = floor.trick?.gale?;
        let near = floor.folks.iter().any(|f| f.pos.distance(pos) < CHAT_REACH);
        (near && self.talk.is_none() && floor.offer(pos, &self.party).is_none() && !self.party.deals.iter().any(|d| d.0 == floor.keep)).then_some(gale)
    }

    /// 주인에게 말을 걸기 전에 가게의 놀이에 먼저 답한다. 놀이가 받았으면 `true`.
    pub(crate) fn haggle(&mut self, pos: Vec3) -> bool {
        self.answer(pos) || self.uncork(pos)
    }

    /// 가게에서 살 것도 말 걸 사람도 앞에 없을 때의 몸짓. 주사위 위로 뛰어내리거나 판을 내려찍으면 던진다. 열쇠는 `step_hand`가 누르는 동안을 본다.
    pub(crate) fn shop_deed(&mut self, i: usize, deed: Deed) -> bool {
        let Some(floor) = self.level.floor.as_ref().filter(|f| f.keep == Place::Hub) else { return false };
        let (Some(at), Some(trick)) = (self.players[i].as_ref().map(|p| p.pos), floor.trick) else { return false };
        let far = (at - die(&trick.dice).0).with_y(0.0).length();
        let hit = match deed {
            Deed::Pound => far < PIT_WIDE,
            Deed::Land(_) => far < 1.1 && at.y > DIE,
            _ => false,
        };
        hit && self.throw(i)
    }

    /// 주사위를 던졌으면 `true`. 제 몫을 다 던진 사람에게는 꿈쩍하지 않는다.
    fn throw(&mut self, i: usize) -> bool {
        let (solo, party) = (self.solo(), &self.party);
        let Some(trick) = self.level.floor.as_mut().and_then(|f| f.trick.as_mut()).filter(|t| t.dice.free(i, solo)) else { return false };
        let n = usize::from(trick.dice.throws[0].is_some());
        trick.dice = Dice { was: trick.dice.face(), age: 0, ..trick.dice };
        trick.dice.throws[n] = Some((i, roll(party, n)));
        self.notify(Event::Cue(cue::THROW), PIT + Vec3::Y * 0.4);
        self.moment(View::watch(v(13.5, 6.4, 7.6), v(14.0, 0.3, 0.5)), ROLL + 20);
        true
    }

    /// 값이 `list`인 물건을 `price`에 팔았다. 거저 준 몫은 적어 두고, 깎아 준 놀이는 처음으로 돌린다.
    pub(crate) fn sold(&mut self, list: u32, price: u32) {
        if price < list {
            let floor = self.level.floor_mut();
            let keep = floor.keep;
            floor.trick = floor.trick.map(|t| Trick { off: 0, dice: Dice { was: t.dice.face(), ..Dice::NEW }, hand: Hand { latch: t.hand.latch, ..Hand::NEW }, ..t });
            self.party.deals.iter_mut().for_each(|d| d.1 |= d.0 == keep);
        }
    }

    /// 앞의 단지를 열었으면 `true`. 불던 바람은 그치고 새 바람이 분다.
    pub(crate) fn uncork(&mut self, pos: Vec3) -> bool {
        let Some((gale, at)) = self.jar(pos) else { return false };
        let left = if self.solo() { BLOW * 2 } else { BLOW };
        let floor = self.level.floor_mut();
        floor.trick = Some(Trick { gale: Some(gale), left, ..Trick::NEW });
        floor.winds = if gale == Gale::Lift { vec![Wind { pos: WELL, radius: 2.4, height: 4.4, group: None, on: true, anyone: true }] } else { vec![] };
        self.notify(Event::Uncork, at + Vec3::Y);
        true
    }

    /// 가게 주인에게 답했으면 `true`. 맞히면 물건 하나가 거저가 되고, 틀리면 바람이 그칠 뿐이다.
    pub(crate) fn answer(&mut self, pos: Vec3) -> bool {
        let Some(gale) = self.asked(pos) else { return false };
        let floor = self.level.floor_mut();
        let (keep, most) = (floor.keep, row(floor.keep).gift.unwrap_or(0));
        let mut scene = gale as usize;
        if gale == Gale::Lift {
            // 거저 줄 물건을 이미 다 가졌으면 그만큼의 동전을 준다.
            let spent = floor.goods.iter().all(|g| g.price > most || self.party.has(g.ware));
            self.party.deals.push((keep, spent));
            if spent {
                self.party.purse += most;
                scene = GALES.len();
            }
            self.notify(Event::Pick, pos + Vec3::Y);
        } else {
            self.hush();
        }
        self.again(Scene::Deal(keep, scene));
        true
    }

    /// 불던 바람을 그친다.
    fn hush(&mut self) {
        let floor = self.level.floor_mut();
        floor.trick = floor.trick.map(|_| Trick::NEW);
        floor.winds.clear();
    }

    /// 가게의 놀이가 한 틱 움직인다.
    pub(crate) fn step_shop(&mut self) {
        match self.level.floor.as_ref().filter(|f| f.trick.is_some()).map(|f| f.keep) {
            Some(Place::Hub) => self.step_dice(),
            Some(Place::Clock) => self.step_hand(),
            Some(_) => self.step_gale(),
            None => {}
        }
    }

    /// 방울에 맞은 주사위를 던지고, 구르는 주사위는 가까이 선 사람을 밀어낸다.
    fn step_dice(&mut self) {
        let at = die(&self.level.floor_mut().trick.unwrap_or(Trick::NEW).dice).0;
        // 빠른 방울은 한 틱에 주사위 앞에서 속까지 가므로 가는 길로 잰다.
        let hit = |s: &crate::Shot| {
            let way = s.vel * DT * 1.5;
            (s.pos + way * ((at - s.pos).dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0)).distance(at) < DIE + 0.15 + s.bubble.radius
        };
        if let Some(n) = self.shots.iter().position(hit)
            && self.throw(self.shots[n].owner)
        {
            let shot = self.shots.remove(n);
            self.notify(Event::Pop(shot.bubble.radius), shot.pos);
        }
        let Some(trick) = self.level.floor_mut().trick.as_mut() else { return };
        let was = trick.dice;
        trick.dice.age = (was.age + 1).min(ROLL);
        let dice = trick.dice;
        let landed = was.rolling() && !dice.rolling();
        if landed {
            trick.off = trick.off.max(haggled(dice.face()));
        }
        // 판에 닿을 때마다 소리가 난다.
        let low = |d: &Dice| die(d).0.y - PIT.y;
        let (before, now, next) = (low(&was), low(&dice), low(&Dice { age: dice.age + 1, ..dice }));
        let knock = dice.rolling() && dice.age > 1 && now <= before && now < next && dice.age < ROLL - 8;
        let (at, rolling) = (die(&dice).0, dice.rolling());
        for p in self.players.iter_mut().flatten().filter(|p| p.active()) {
            let away = (p.pos - at).with_y(0.0);
            let near = away.length() < DIE + RADIUS + 0.15 && p.pos.y - at.y < DIE + RADIUS + 0.2;
            if rolling && near {
                p.pos += away.normalize_or(Vec3::Z) * 9.0 * DT;
                p.vel.y = p.vel.y.max(if was.age == 0 { 8.0 } else { 3.0 });
            }
        }
        // 구르는 동안은 몸을 막지 않고, 멎은 자리에 사람이 없어야 다시 막는다.
        let clear = self.players.iter().flatten().all(|p| (p.pos - at).with_y(0.0).length() > DIE + RADIUS + 0.1 || p.pos.y > at.y + DIE + RADIUS - 0.05);
        if let Some(b) = self.level.blocks.iter_mut().find(|b| b.half == Vec3::splat(DIE)) {
            let shown = b.center.y > -10.0;
            b.center = if !rolling && (shown || clear) { at } else { at.with_y(-40.0) };
        }
        if knock {
            self.notify(Event::Cue(cue::KNOCK), at - Vec3::Y * DIE);
        }
        if landed {
            let (n, high) = match dice.face() {
                20 => (1, true),
                10.. => (0, true),
                _ => (2, false),
            };
            self.notify(Event::Cue(if high { cue::HIGH } else { cue::LOW }), at + Vec3::Y);
            // 두 번째마저 낮아도 앞에서 이겼으면 다시 던지라고 하지 않는다.
            if high || dice.throws[1].is_none() {
                self.tell(Scene::Deal(Place::Hub, n));
            }
        }
    }

    /// 바늘이 내려오고, 고리 안에서 누르는 열쇠가 그 바늘을 밀고 당기고 잡는다.
    fn step_hand(&mut self) {
        let solo = self.solo();
        let Some(Trick { mut off, mut hand, .. }) = self.level.floor_mut().trick else { return };
        let before = hand;
        let mut near = false;
        hand.keys = [false; 2];
        for i in 0..2 {
            let here = self.players[i].as_ref().filter(|p| p.active() && (p.pos - KEYS).with_y(0.0).length() < KEY_REACH);
            near |= here.is_some();
            hand.keys[i] |= here.is_some_and(|p| p.held.spell);
            // 혼자면 한 번 눌러 짝의 열쇠를 걸어 두고, 다시 누르거나 고리를 떠나면 풀린다.
            if solo && let Some(p) = &self.players[i] {
                let press = p.held.other && !hand.before;
                hand.latch[1 - i] = here.is_some() && hand.latch[1 - i] != press;
                hand.latch[i] = false;
                hand.before = p.held.other;
            }
        }
        if !solo {
            hand.latch = [false; 2];
        }
        (0..2).for_each(|i| hand.keys[i] |= hand.latch[i]);
        let grabbed = (0..2).any(|i| hand.keys[i] && !before.keys[i]);
        let mut cues = vec![];
        if hand.shut > 0 {
            hand.shut -= 1;
            (hand.grip, hand.drop) = (0, if hand.shut == 0 { 0.0 } else { hand.drop });
        } else if off > 0 && !grabbed {
            // 새긴 값은 그대로 두고 기다린다. 열쇠를 새로 잡아야 바늘이 다시 풀린다.
        } else {
            off = 0;
            let step = 1.0 / FALL;
            let sealed = before.grip >= TIGHT && hand.off() > 0;
            hand.grip = if hand.keys == [true; 2] { hand.grip + 1 } else { 0 };
            match hand.keys {
                [true, true] => cues.extend((hand.grip == TIGHT).then_some(cue::TIGHT)),
                _ if sealed => {
                    off = hand.off();
                    cues.push(cue::SEAL);
                }
                [true, false] => hand.drop += 2.0 * step,
                [false, true] => hand.drop = (hand.drop - 2.0 * step).max(0.0),
                _ => hand.drop += step,
            }
            if hand.drop >= 1.0 {
                (hand.drop, hand.shut) = (1.0, SHUTTER);
                // 아무도 바늘을 잡지 않는 동안은 조용히 여닫는다.
                cues.extend(near.then_some(cue::SLAM));
            }
        }
        if let Some(t) = self.level.floor_mut().trick.as_mut() {
            (t.off, t.hand) = (off, hand);
        }
        if grabbed && before.shut == 0 {
            self.notify(Event::Cue(cue::GRAB), KEYS + Vec3::Y * 0.8);
        }
        for n in cues {
            self.notify(Event::Cue(n), if n == cue::TIGHT { KEYS + Vec3::Y } else { DIAL });
            match n {
                cue::SEAL => {
                    self.tell(Scene::Deal(Place::Clock, usize::from(off >= 25)));
                }
                cue::SLAM => {
                    self.tell(Scene::Deal(Place::Clock, 2));
                }
                _ => {}
            }
        }
    }

    /// 단지에서 나온 바람이 몸을 옮긴다. 벽은 다음 틱에 `step_player`가 막는다.
    fn step_gale(&mut self) {
        let Some(trick) = self.level.floor.as_mut().and_then(|f| f.trick.as_mut()) else { return };
        let Some(gale) = trick.gale else { return };
        trick.left -= 1;
        let done = trick.left == 0;
        for p in self.players.iter_mut().flatten().filter(|p| p.active()) {
            let out = (p.pos - WELL).with_y(0.0);
            p.pos += DT * DRIFT * match gale {
                Gale::Push => DRIFT_WAY,
                Gale::Whirl => out.normalize_or_zero().cross(Vec3::NEG_Y),
                Gale::Lift | Gale::Hush => Vec3::ZERO,
            };
        }
        if done {
            self.hush();
        }
    }

    /// 상점에 있으면 멈춰 있는 바깥 층, 아니면 지금 층.
    pub(crate) fn main_level(&self) -> &Level {
        self.outside.as_ref().map_or(&self.level, |o| &o.level)
    }
}

impl Player {
    /// 하던 일을 모두 멈추고 `at`에 세운다. 버블에 싸인 사람은 그대로 싸인 채 옮긴다.
    pub(crate) fn seat(&mut self, at: Vec3, facing: Vec3) {
        if self.active() {
            self.enter_bubble();
            self.state = State::Active;
        }
        (self.pos, self.prev_pos, self.safe, self.stood, self.facing) = (at, at, at, at.y - RADIUS, facing);
        (self.launch_window, self.launched, self.stun, self.flip) = (0, 0, 0, 0);
    }
}

/// 가게에 든 봇. 살 것을 정해 두지 않으므로 바로 나간다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let goal = floor.doors[0].pos + Vec3::Z;
    Input { stick: crate::castle::walk(w, i, goal), special: w.tick % 30 < 2 && goal.distance(p.pos) < 1.4, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::{BOUNTY, PLACES};
    use crate::rpg::{Event, FAN, HOPPER};

    const IDLE: Input = Input::IDLE;
    const PRESS: Input = Input { special: true, ..IDLE };

    fn run(w: &mut World, ticks: u32, inputs: [Input; 2]) {
        (0..ticks).for_each(|_| w.step(inputs));
    }

    /// 문이 열리는 동안 보이던 화면이 다 열린 다음에 다른 곳으로 건너뛰지 않는다.
    #[test]
    fn opening_doors_already_show_the_first_view() {
        for (place, title) in PLACES.map(|p| (p, false)).into_iter().chain([(Place::Garden, true)]) {
            let mut w = World::new(Level::of(if title { place } else { Place::Rooms }));
            w.join(0);
            if title { w.unveil() } else { w.depart(place, 0) }
            while w.curtain().is_none_or(|c| c.ticks < GRAND.done - 1) {
                w.step([IDLE; 2]);
            }
            let seen = w.cameras[0].eye();
            run(&mut w, 4, [IDLE; 2]);
            assert!(w.cameras[0].eye().distance(seen) < 1.5, "{place:?} {seen} {}", w.cameras[0].eye());
        }
    }

    /// 화면이 어두워지는 동안 창을 떠나도 새 층은 멈춘 채로 열린다.
    #[test]
    fn a_pause_during_the_doors_holds_on_the_other_side() {
        for ticks in [1, GRAND.swap - 1, GRAND.swap + 1] {
            let mut w = World::new(Level::of(Place::Hub));
            w.join(0);
            w.depart(Place::Garden, 0);
            run(&mut w, ticks, [IDLE; 2]);
            w.pause();
            run(&mut w, GRAND.done + 5, [IDLE; 2]);
            assert!(w.place() == Place::Garden && w.menu.is_some() && w.curtain().is_none(), "{ticks}");
        }
    }

    /// 문을 지나는 동안 한 사람이 떠나도 남은 사람이 건너편에서 이어 간다.
    #[test]
    fn a_partner_leaving_during_the_doors_does_not_hold_them() {
        for ticks in [1, ROOM.swap - 1, ROOM.swap + 1, ROOM.open + 1] {
            for gone in 0..2 {
                let mut w = World::new(Level::of(Place::Garden));
                w.join(0);
                w.join(1);
                let end = w.level.floor.as_ref().unwrap().passages[0].ends[1].0;
                w.depart(Place::Garden, 0);
                run(&mut w, ticks, [IDLE; 2]);
                w.leave(gone);
                run(&mut w, ROOM.done, [IDLE; 2]);
                let left = w.players[1 - gone].as_ref().unwrap();
                assert!(w.curtain().is_none() && left.pos.distance(end) < 4.0, "{ticks} {gone} {}", left.pos);
            }
        }
    }

    fn shop_door(w: &World) -> Option<Door> {
        w.level.floor.as_ref().unwrap().doors.iter().find(|d| d.to == Place::Shop).cloned()
    }

    /// 드러난 상점 문 앞에 모두 선다.
    fn at_door(place: Place, players: usize) -> World {
        let mut w = World::new(Level::of(place));
        w.drain = false;
        (0..players).for_each(|i| w.join(i));
        let door = shop_door(&w).unwrap();
        door.hidden.into_iter().for_each(|b| w.level.blocks[b].reveal());
        for (i, p) in w.players.iter_mut().flatten().enumerate() {
            p.seat(door.pos + Vec3::new(i as f32 - 0.5, RADIUS, 1.2), Vec3::NEG_Z);
        }
        w.level.enemies.clear();
        run(&mut w, 5, [IDLE; 2]);
        w
    }

    #[test]
    fn shop_keeps_the_outside_exactly_as_it_was() {
        for place in PLACES {
            let probe = World::new(Level::of(place));
            if shop_door(&probe).is_none() {
                continue;
            }
            for players in [1, 2] {
                let mut w = at_door(place, players);
                let (tick, saved) = (w.tick, serde_json::to_value(w.save().progress).unwrap());
                w.step([PRESS, IDLE]);
                run(&mut w, LIGHT.done + 2, [IDLE; 2]);
                assert_eq!(w.place(), Place::Shop, "{place:?}");
                assert_eq!(serde_json::to_value(w.save().progress).unwrap(), saved);
                run(&mut w, 300, [IDLE; 2]);
                assert!(!w.paused() && w.finished.is_none());
                w.step([PRESS, IDLE]);
                run(&mut w, LIGHT.done + 1, [IDLE; 2]);
                assert!(w.place() == place && w.tick <= tick + 5 && w.outside.is_none(), "{place:?}");
                assert_eq!(serde_json::to_value(w.save().progress).unwrap(), saved);
                let door = shop_door(&w).unwrap().pos;
                assert!(w.players.iter().flatten().all(|p| p.pos.distance(door) < 2.5));
            }
        }
    }

    /// 화면이 다 가려진 다음에야 장면이 바뀐다.
    #[test]
    fn scene_changes_only_behind_shut_doors() {
        let mut w = at_door(Place::Hub, 2);
        w.step([PRESS, IDLE]);
        let (mut before, mut last) = (w.place(), false);
        while let Some(c) = w.curtain() {
            if w.place() != before {
                assert!(last && c.covers() && c.to == w.place());
                before = w.place();
            }
            last = c.covers();
            w.step([IDLE; 2]);
        }
        assert_eq!(before, Place::Shop);
    }

    /// 새 층이 준비된 뒤에 새로 누른 버튼만 문을 빨리 열고, 그 버튼은 아무 일도 하지 않는다.
    #[test]
    fn a_fresh_press_hurries_only_the_opening() {
        let held = [Input { jump: true, special: true, ..IDLE }; 2];
        let ticks = |inputs: &dyn Fn(u32) -> [Input; 2]| {
            let mut w = at_door(Place::Hub, 2);
            w.depart(Place::Garden, 0);
            let n = (1..).find(|&n| {
                w.step(inputs(n));
                w.curtain().is_none()
            });
            w.step(inputs(n.unwrap()));
            assert!(w.place() == Place::Garden && w.players.iter().flatten().all(|p| p.vel.y <= 0.0) && w.shots.is_empty());
            n.unwrap()
        };
        assert_eq!(ticks(&|_| [IDLE; 2]), GRAND.done);
        assert_eq!(ticks(&|_| held), GRAND.done, "누르고 있던 버튼");
        assert_eq!(ticks(&|n| if n < GRAND.swap - 5 { held } else { [IDLE; 2] }), GRAND.done, "어두워지는 동안 누른 버튼");
        let fast = ticks(&|n| if n > GRAND.swap + 5 { held } else { [IDLE; 2] });
        assert!((GRAND.swap + 40..GRAND.done - 30).contains(&fast), "{fast}");
    }

    /// 시작 화면의 어둠을 이어받아, 다 열린 다음에야 이야기가 시작된다.
    #[test]
    fn the_first_story_waits_until_the_doors_are_open() {
        let mut w = World::new(Level::of(Place::Garden));
        w.story = true;
        w.join(0);
        w.unveil();
        assert!(w.curtain().is_some_and(|c| c.covers() && c.to == Place::Garden));
        while w.curtain().is_some() {
            assert!(w.talk.is_none() && w.tick == 0);
            w.step([IDLE; 2]);
        }
        run(&mut w, 3, [IDLE; 2]);
        assert!(w.talk.is_some());
    }

    /// 벽을 쏘기 전에는 문이 없다.
    #[test]
    fn hidden_doors_appear_when_shot() {
        for place in PLACES {
            let mut w = World::new(Level::of(place));
            // 앞의 층을 깨야 열리는 층의 기록도 불러올 수 있다.
            PLACES.into_iter().filter(|&p| p != place).for_each(|p| w.party.clear(p));
            w.join(0);
            let Some(Door { pos, hidden: Some(block), .. }) = shop_door(&w) else { continue };
            w.level.enemies.iter_mut().for_each(|e| e.alive = false);
            w.players[0].as_mut().unwrap().seat(pos + Vec3::new(0.0, RADIUS, 1.5), Vec3::NEG_Z);
            run(&mut w, 5, [IDLE; 2]);
            assert!(w.level.door(pos + Vec3::Y).is_none() && w.level.blocks[block].look == Look::Secret, "{place:?}");
            w.players[0].as_mut().unwrap().facing = Vec3::NEG_Z;
            w.step([Input { attack: true, ..IDLE }, IDLE]);
            run(&mut w, 60, [IDLE; 2]);
            assert!(w.level.door(pos + Vec3::Y).is_some(), "{place:?}");
            // 저장했다 불러와도 드러난 채다.
            let mut again = World::new(Level::of(place));
            assert!(again.restore(&w.save()) && again.level.door(pos + Vec3::Y).is_some());
        }
    }

    /// 정원의 상점에 들어간 한 사람. 첫 이야기는 이미 들었다.
    fn inside(story: bool) -> World {
        let mut w = at_door(Place::Garden, 1);
        w.story = story;
        w.told = vec![Scene::Start];
        w.step([PRESS, IDLE]);
        run(&mut w, LIGHT.done + 2, [IDLE; 2]);
        w
    }

    #[test]
    fn shop_takes_exactly_the_price() {
        let mut w = inside(false);
        let at = |w: &World, ware: Ware| w.level.floor.as_ref().unwrap().goods.iter().find(|g| g.ware == ware).unwrap().pos;
        let mut buy = |ware: Ware, purse: u32| {
            w.party.purse = purse;
            let spot = at(&w, ware).with_y(RADIUS) + Vec3::Z * 1.3;
            w.players[0].as_mut().unwrap().seat(spot, Vec3::NEG_Z);
            run(&mut w, 5, [IDLE; 2]);
            w.step([PRESS, IDLE]);
            (w.party.has(ware), w.party.purse, w.heroes[0].weapon)
        };
        assert_eq!(buy(Ware::Boots, 9), (false, 9, 0));
        assert_eq!(buy(Ware::Boots, 12), (true, 2, 0));
        assert_eq!(buy(Ware::Boots, 12), (true, 12, 0));
        assert_eq!(buy(Ware::Weapon(FAN), 6), (true, 0, FAN));
    }

    /// 동전을 다 모으고 적을 다 쓰러뜨리면 그 층의 물건을 모두 살 수 있다.
    #[test]
    fn every_shop_is_affordable() {
        for place in PLACES.into_iter().filter(|p| *p != Place::Hub) {
            let l = Level::of(place);
            let f = l.floor.as_ref().unwrap();
            let all = f.coins.len() as u32 + BOUNTY * l.enemies.len() as u32;
            assert!(all >= f.wares.iter().map(|w| w.1).sum(), "{place:?} {all}");
        }
    }

    /// 방을 둘러보이는 동안은 기다렸다가 인사하고, 다시 오면 둘러보이지도 인사하지도 않는다.
    #[test]
    fn keeper_says_hello_the_first_time() {
        for calm in [false, true] {
            let mut w = at_door(Place::Garden, 1);
            (w.story, w.told, w.calm) = (true, vec![Scene::Start], calm);
            w.step([PRESS, IDLE]);
            let (mut toured, mut last) = (0, w.reveal.is_some());
            while w.talk.is_none() {
                last = w.reveal.is_some();
                toured += u32::from(last && w.place() == Place::Shop && w.curtain().is_none());
                w.step([IDLE; 2]);
            }
            assert_eq!((toured > 30, last && !calm), (!calm, false), "{calm} {toured}");
            assert_eq!(w.talk.take().map(|t| t.scene), Some(Scene::Meet(Place::Garden)));
            for _ in 0..2 {
                w.depart(Place::Shop, 0);
                run(&mut w, LIGHT.done + 2, [IDLE; 2]);
            }
            assert!(w.place() == Place::Shop && w.reveal.is_none() && w.talk.is_none());
        }
    }

    /// 정원을 이미 깬 기록으로 처음 들르면 도둑을 묻지 않고, 그 인사도 한 번뿐이다.
    #[test]
    fn a_late_guest_hears_a_shorter_hello_once() {
        let mut w = at_door(Place::Garden, 1);
        (w.story, w.told) = (true, vec![Scene::Start]);
        w.party.cleared.push(Place::Garden);
        w.step([PRESS, IDLE]);
        while w.talk.is_none() {
            w.step([IDLE; 2]);
        }
        assert_eq!(w.talk.take().map(|t| t.scene), Some(Scene::Late(Place::Garden)));
        for _ in 0..2 {
            w.depart(Place::Shop, 0);
            run(&mut w, LIGHT.done + 2, [IDLE; 2]);
        }
        assert!(w.place() == Place::Shop && w.reveal.is_none() && w.talk.is_none());
    }

    /// 들어서는 화면은 저마다 다른 곳에서 시작해, 놀던 화면의 자리에서 끝난다.
    #[test]
    fn the_entry_shot_ends_on_the_resting_view() {
        for (keep, from, near) in [(Place::Garden, WELL, 2.0), (Place::Hub, PIT, 6.0), (Place::Clock, DIAL, 6.0)] {
            let shop = row(keep);
            let (Some(View::Rail { eye, look, .. }), View::Fixed(rest)) = (shop.entry, shop.view) else { panic!("움직이는 화면과 멎은 화면이어야 한다") };
            assert!((eye[1], look[1]) == (rest.eye, rest.target) && (eye[0] - from).with_y(0.0).length() < near, "{keep:?}");
        }
    }

    /// 층마다 제 문으로만 제 가게에 들어간다. 아직 가게가 없는 층은 모리의 상점으로 간다.
    #[test]
    fn each_door_opens_the_shop_of_its_own_stage() {
        for place in PLACES.into_iter().filter(|&p| shop_door(&World::new(Level::of(p))).is_some()) {
            let mut w = at_door(place, 1);
            let name = w.title(Place::Shop);
            w.step([PRESS, IDLE]);
            run(&mut w, LIGHT.done + 2, [IDLE; 2]);
            let (keep, who, title) = match place {
                Place::Garden => (place, Speaker::Peddler(place), "달래의 바람 가게"),
                Place::Clock => (place, Speaker::Peddler(place), "한결의 태엽 가게"),
                _ => (Place::Hub, Speaker::Keeper, "모리의 상점"),
            };
            let floor = w.level.floor.as_ref().unwrap();
            assert!(floor.keep == keep && floor.folks[0].who == who && floor.trick.is_some(), "{place:?}");
            assert!(w.title(Place::Shop) == name && name == title, "{place:?} {name}");
        }
    }

    /// `i`가 단지를 열고, `who`가 달래에게 가서 답한다. 길은 봇처럼 걷는 대신 옮겨 세우되, 바람이 부는 시간은 그대로 흐른다.
    fn play(w: &mut World, gale: Gale, i: usize, who: usize) {
        let jar = GALES.into_iter().find(|g| g.0 == gale).unwrap().1;
        let mut act = |i: usize, at: Vec3, wait: u32| {
            w.players[i].as_mut().unwrap().seat(at.with_y(RADIUS), Vec3::NEG_Z);
            run(w, wait, [IDLE; 2]);
            let mut input = [IDLE; 2];
            input[i] = PRESS;
            w.step(input);
            w.step([IDLE; 2]);
        };
        act(i, jar + (jar - WELL).normalize() * 1.1, 2);
        act(who, row(Place::Garden).stand + v(-1.2, 0.0, 1.6), 2);
    }

    /// `alone`이면 그 번호의 사람만 남아 정원의 상점에 있다.
    fn party(players: usize, alone: usize) -> World {
        visit(Place::Garden, players, alone)
    }

    /// 방을 둘러보이는 동안의 버튼은 화면을 서두를 뿐이라 다 볼 때까지 기다린다.
    fn look_round(w: &mut World) {
        while w.reveal.is_some() {
            w.step([IDLE; 2]);
        }
    }

    fn visit(place: Place, players: usize, alone: usize) -> World {
        let mut w = at_door(place, 2);
        w.step([PRESS, IDLE]);
        run(&mut w, LIGHT.done + 2, [IDLE; 2]);
        look_round(&mut w);
        if players == 1 {
            w.leave(1 - alone);
        }
        // 문 앞의 동전을 주웠을 수 있다.
        w.party.purse = 0;
        w
    }

    fn cost(w: &World, ware: Ware) -> u32 {
        let floor = w.level.floor.as_ref().unwrap();
        floor.price(floor.goods.iter().find(|g| g.ware == ware).unwrap(), &w.party)
    }

    fn take(w: &mut World, ware: Ware) {
        let at = w.level.floor.as_ref().unwrap().goods.iter().find(|g| g.ware == ware).unwrap().pos;
        let i = usize::from(w.players[0].is_none());
        w.players[i].as_mut().unwrap().seat(at.with_y(RADIUS) + Vec3::Z * 1.3, Vec3::NEG_Z);
        run(w, 5, [IDLE; 2]);
        // 짝은 문 앞에 서 있을 수 있어, 사는 사람만 누른다.
        let mut inputs = [IDLE; 2];
        inputs[i] = PRESS;
        w.step(inputs);
        w.step([IDLE; 2]);
    }

    /// 혼자서도, 누가 단지를 열고 누가 답해도 이길 수 있다. 상은 한 번뿐이고 저장했다 불러와도, 나갔다 와도 그대로다.
    #[test]
    fn the_right_wind_wins_one_thing_once() {
        for (players, i, who) in [(1, 0, 0), (1, 1, 1), (2, 0, 1), (2, 1, 0), (2, 0, 0), (2, 1, 1)] {
            let mut w = party(players, i);
            assert_eq!([Ware::Lens, Ware::Weapon(HOPPER), Ware::Boots].map(|g| cost(&w, g)), [5, 8, 10]);
            play(&mut w, Gale::Lift, i, who);
            assert_eq!(w.party.deals, [(Place::Garden, false)], "{players} {i} {who}");
            // 다시 맞혀도 더 받지 않는다.
            play(&mut w, Gale::Lift, i, who);
            assert_eq!((w.party.deals.len(), w.party.purse), (1, 0));
            let mut again = World::new(Level::of(Place::Garden));
            assert!(again.restore(&serde_json::from_str(&serde_json::to_string(&w.save()).unwrap()).unwrap()));
            assert_eq!(again.party.deals, w.party.deals);
            for _ in 0..2 {
                w.depart(Place::Shop, 0);
                run(&mut w, LIGHT.done + 2, [IDLE; 2]);
            }
            w.party.purse = 0;
            assert_eq!([Ware::Lens, Ware::Weapon(HOPPER), Ware::Boots].map(|g| cost(&w, g)), [0, 0, 10]);
            // 장화는 여덟 닢이 넘어 돈이 있어야 한다.
            take(&mut w, Ware::Boots);
            assert!(!w.party.has(Ware::Boots));
            take(&mut w, Ware::Weapon(HOPPER));
            assert!(w.party.has(Ware::Weapon(HOPPER)) && w.party.purse == 0 && w.party.deals == [(Place::Garden, true)], "{players} {i} {who}");
            assert_eq!(cost(&w, Ware::Lens), 5);
            play(&mut w, Gale::Lift, i, who);
            assert_eq!(w.party.deals, [(Place::Garden, true)]);
            let mut again = World::new(Level::of(Place::Garden));
            assert!(again.restore(&w.save()) && again.party.deals == [(Place::Garden, true)]);
        }
    }

    /// 혼자 걸어서도 바람이 그치기 전에 달래에게 닿는다.
    #[test]
    fn one_player_can_walk_the_answer_in_time() {
        for i in [0, 1] {
            let mut w = party(1, i);
            w.players[i].as_mut().unwrap().seat(GALES[0].1.with_y(RADIUS) + Vec3::Z * 1.2, Vec3::NEG_Z);
            run(&mut w, 3, [IDLE; 2]);
            let mut inputs = [IDLE; 2];
            inputs[i] = PRESS;
            w.step(inputs);
            // 난간과 단지를 남쪽으로 돌아간다.
            let mut path = [v(10.0, 0.0, 3.6), v(13.8, 0.0, 3.4), v(13.9, 0.0, -1.5)].into_iter().peekable();
            while let Some(&goal) = path.peek() {
                let mut inputs = [IDLE; 2];
                inputs[i].stick = crate::castle::walk(&w, i, goal);
                w.step(inputs);
                if w.players[i].as_ref().unwrap().pos.distance(goal.with_y(RADIUS)) < 0.6 {
                    path.next();
                }
                assert!(w.level.floor.as_ref().unwrap().trick.unwrap().gale.is_some(), "바람이 먼저 그쳤다: {goal}");
            }
            let mut inputs = [IDLE; 2];
            inputs[i] = PRESS;
            w.step(inputs);
            assert_eq!(w.party.deals, [(Place::Garden, false)]);
        }
    }

    /// 틀려도 바람이 그칠 뿐이고 동전도 체력도 그대로다. 맞히지 않아도 제값에 살 수 있다.
    #[test]
    fn a_wrong_wind_costs_nothing_and_list_price_always_works() {
        for gale in [Gale::Push, Gale::Whirl, Gale::Hush] {
            let mut w = party(2, 0);
            w.party.purse = 29;
            let before = (w.party.clone(), w.heroes.each_ref().map(|h| h.hp));
            play(&mut w, gale, 0, 1);
            let trick = w.level.floor.as_ref().unwrap().trick.unwrap();
            assert!(trick.gale.is_none(), "{gale:?}");
            assert!((&w.party, w.heroes.each_ref().map(|h| h.hp)) == (&before.0, before.1), "{gale:?}");
            for (ware, left) in [(Ware::Lens, 24), (Ware::Boots, 14), (Ware::Weapon(FAN), 8), (Ware::Weapon(HOPPER), 0)] {
                take(&mut w, ware);
                assert!(w.party.has(ware) && w.party.purse == left, "{gale:?} {ware:?} {}", w.party.purse);
            }
            assert!(w.party.deals.is_empty());
        }
    }

    /// 거저 줄 물건을 다 가졌으면 그 값만큼 동전을 준다.
    #[test]
    fn winning_with_nothing_left_to_take_pays_coins() {
        let mut w = party(1, 0);
        w.party.wares.push(Ware::Lens);
        [FAN, HOPPER].into_iter().for_each(|n| w.party.own(n));
        play(&mut w, Gale::Lift, 0, 0);
        assert_eq!((w.party.purse, &w.party.deals[..]), (8, &[(Place::Garden, true)][..]));
        assert_eq!(cost(&w, Ware::Boots), 10);
    }

    /// 바람마다 몸을 다르게 움직이고, 정해진 때에 그친다. 벽과 화면 밖으로 밀어내지 않는다.
    #[test]
    fn each_wind_moves_a_body_its_own_way() {
        for (players, long) in [(1, BLOW * 2), (2, BLOW)] {
            for (gale, jar) in GALES {
                let mut w = party(players, 0);
                w.players[0].as_mut().unwrap().seat(jar.with_y(RADIUS) + (jar - WELL).normalize() * 1.1, Vec3::NEG_Z);
                run(&mut w, 3, [IDLE; 2]);
                w.step([PRESS, IDLE]);
                assert!(w.notices.iter().any(|n| n.event == Event::Uncork) && w.level.floor.as_ref().unwrap().trick.unwrap().gale == Some(gale), "{gale:?}");
                // 우물 바로 앞에 선다.
                let from = WELL + v(0.0, RADIUS, 1.9);
                w.players[0].as_mut().unwrap().seat(from, Vec3::NEG_Z);
                let (mut high, mut far, mut swept, mut ticks) = (0.0f32, 0.0f32, 0.0f32, 1);
                while w.level.floor.as_ref().unwrap().trick.unwrap().gale.is_some() {
                    w.step([IDLE; 2]);
                    ticks += 1;
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.active() && (p.pos - WELL).with_y(0.0).length() < 7.0 && p.pos.z < 5.0, "{gale:?} {}", p.pos);
                    (high, far, swept) = (high.max(p.pos.y), far.max(p.pos.distance(from)), swept.min(p.pos.z));
                }
                assert!((ticks as i32 - long as i32).abs() <= 1, "{gale:?} {ticks}");
                let moved = [high > 2.5, high < 1.5 && far > 3.0, swept < -1.0, far < 0.3];
                assert!(moved[gale as usize], "{gale:?} {high} {far} {swept}");
                run(&mut w, 90, [IDLE; 2]);
                assert!(w.level.floor.as_ref().unwrap().winds.is_empty() && w.players[0].as_ref().unwrap().ground.is_some());
            }
        }
    }

    /// 단지와 물건과 문과 주인의 자리가 겹쳐 엉뚱한 일을 하지 않는다.
    #[test]
    fn every_spot_in_dallae_s_shop_does_its_own_thing() {
        let mut w = World::new(Level::shop(Place::Garden));
        w.join(0);
        w.story = true;
        let floor = w.level.floor.clone().unwrap();
        let up = Vec3::Y * RADIUS;
        for (gale, at) in GALES {
            for n in 0..8 {
                let p = at + up + Quat::from_rotation_y(n as f32) * Vec3::X * 0.9;
                assert!(w.level.door(p).is_none() && w.jar(p).is_some_and(|j| j.0 == gale), "{gale:?} {p}");
            }
        }
        for good in &floor.goods {
            let p = good.pos.with_y(RADIUS) + Vec3::Z * 1.3;
            assert!(w.level.door(p).is_none() && w.jar(p).is_none() && floor.offer(p, &w.party).is_some_and(|g| g.ware == good.ware), "{:?}", good.ware);
        }
        let p = floor.folks[0].pos + v(-1.0, RADIUS, 1.3);
        assert!(w.level.door(p).is_none() && w.jar(p).is_none() && w.neighbor(p).is_some());
    }

    /// 정원에서 모리가 알려 주던 실마리를 달래가 모두 말한다.
    #[test]
    fn dallae_carries_every_clue_mori_gave() {
        let lines: String = crate::chat::meet(Place::Garden).iter().map(|l| l.text).collect();
        for clue in ["두건 쓴 그림자", "창밖", "노래가 끝나기 전에", "멎었소", "창에 바짝", "흙의 원소", "나선 나무 위쪽"] {
            assert!(lines.contains(clue), "{clue}");
        }
    }

    /// 상점의 상을 모르던 때의 저장 파일도 열리고, 모리의 인사를 들은 기록도 남아 있다.
    #[test]
    fn saves_from_before_the_shops_still_open() {
        let mut w = at_door(Place::Garden, 1);
        w.told = vec![Scene::Start, Scene::Shop, Scene::Chat(Speaker::Keeper, 2)];
        let mut old = serde_json::to_value(w.save()).unwrap();
        assert!(old["progress"]["party"].as_object_mut().unwrap().remove("deals").is_some());
        let mut again = World::new(Level::of(Place::Garden));
        assert!(again.restore(&serde_json::from_value(old).unwrap()));
        assert!(again.party.deals.is_empty() && again.told == w.told);
    }

    /// 빚은 과일을 반만 듣게 하고, 저장되며, 보스가 쓰러지면 갚는다. 예전 저장에는 빚이 없다.
    #[test]
    fn a_debt_halves_fruit_until_a_boss_falls() {
        let healed = |debt: u32| {
            let mut w = at_door(Place::Garden, 1);
            (w.party.debt, w.heroes[0].hp) = (debt, 10.0);
            let at = w.players[0].as_ref().unwrap().pos;
            w.level.fruits = vec![crate::level::Fruit { pos: at, ..w.level.fruits[0].clone() }];
            w.step([IDLE; 2]);
            w.heroes[0].hp - 10.0
        };
        let (full, half) = (healed(0), healed(30));
        assert!(full > 1.0 && (half * 2.0 - full).abs() < 0.2, "{full} {half}");

        let mut w = at_door(Place::Garden, 1);
        w.party.debt = 30;
        let mut old = serde_json::to_value(w.save()).unwrap();
        let mut again = World::new(Level::of(Place::Garden));
        assert!(again.restore(&serde_json::from_value(old.clone()).unwrap()) && again.party.debt == 30);
        assert!(old["progress"]["party"].as_object_mut().unwrap().remove("debt").is_some());
        assert!(again.restore(&serde_json::from_value(old).unwrap()) && again.party.debt == 0);

        w = World::new(Level::of(Place::Garden));
        w.join(0);
        w.party.debt = 30;
        let boss = w.level.floor_mut().boss.as_mut().unwrap();
        (boss.awake, boss.shield, boss.hp, boss.phase) = (true, 0, 1.0, boss.turns().len() as u32);
        let at = boss.pos;
        assert!(w.strike_boss(1e6, None, at) && w.party.cleared == [Place::Garden] && w.party.debt == 0);
    }

    fn trick(w: &World) -> Trick {
        w.level.floor.as_ref().unwrap().trick.unwrap()
    }

    /// `i`가 남쪽에서 방울로 주사위를 맞히거나, 그 위로 뛰어내린다. 멎을 때까지 기다린다.
    fn throw(w: &mut World, i: usize, stomp: bool) {
        w.players[1 - i].iter_mut().for_each(|p| p.seat(v(6.0, RADIUS, 2.5), Vec3::NEG_Z));
        let from = if stomp { PIT + v(0.0, 2.2, 0.0) } else { PIT + v(0.0, RADIUS, 3.0) };
        w.players[i].as_mut().unwrap().seat(from, Vec3::NEG_Z);
        let mut inputs = [IDLE; 2];
        inputs[i].attack = !stomp;
        run(w, 3, [IDLE; 2]);
        w.step(inputs);
        run(w, 50, [IDLE; 2]);
        run(w, ROLL, [IDLE; 2]);
        assert!(!trick(w).dice.rolling());
    }

    /// 무엇을 갖고 있든 두 번 던지면 하나는 10이 넘고, 수는 1에서 20까지 고루 나온다.
    #[test]
    fn the_better_of_two_throws_always_wins() {
        let mut seen = std::collections::HashSet::new();
        for (cleared, wares, weapons) in (0..6).flat_map(|a| (0..12).flat_map(move |b| (0..8).map(move |c| (a, b, c)))) {
            let party = Party { cleared: vec![Place::Garden; cleared], wares: vec![Ware::Cake; wares], weapons: vec![FAN; weapons], ..World::new(Level::of(Place::Hub)).party };
            let faces = [0, 1].map(|n| roll(&party, n));
            assert!(faces.iter().all(|f| (1..=20).contains(f)) && faces[0].max(faces[1]) >= 10, "{cleared} {wares} {weapons} {faces:?}");
            seen.extend(faces);
        }
        assert_eq!(seen.len(), 20);
    }

    /// 마주 보는 면의 합은 21이고, 멎은 주사위는 나온 수를 위로 두고 가운데에 놓인다.
    #[test]
    fn a_settled_die_shows_its_number_on_top() {
        for n in 1..=20 {
            assert!((side(n).0 + side(21 - n).0).length() < 1e-4, "{n}");
            assert!((1..=20).all(|m| m == n || side(n).0.dot(side(m).0) < 0.8));
            let dice = Dice { throws: [Some((0, n)), None], age: ROLL, was: 7 };
            let (at, rot) = die(&dice);
            assert!((rot * side(n).0).y > 0.999 && (rot * side(n).1).z < -0.999 && at.distance(PIT + Vec3::Y * (DIE - SUNK)) < 1e-3, "{n}");
            // 구르는 동안 판을 벗어나지 않고, 튀듯 건너뛰지 않는다.
            for age in 0..ROLL {
                let (a, b) = (die(&Dice { age, ..dice }), die(&Dice { age: age + 1, ..dice }));
                assert!((a.0 - PIT).with_y(0.0).length() < PIT_WIDE - DIE && a.0.y >= DIE - SUNK - 1e-3 && a.0.distance(b.0) < 0.4, "{n} {age}");
            }
        }
    }

    /// 혼자면 두 번, 둘이면 한 번씩 던진다. 방울로도 발로도 던지고, 나갔다 와도 같은 수가 나온다. 깎은 값은 물건 하나에만 듣는다.
    #[test]
    fn the_die_is_won_alone_and_together_and_never_rerolls() {
        for (players, who, stomp) in [(1, [0, 0], [false, true]), (1, [1, 1], [true, false]), (2, [0, 1], [true, false]), (2, [1, 0], [false, false])] {
            let mut w = visit(Place::Hub, players, who[0]);
            w.party.purse = 60;
            let before = (w.party.clone(), w.heroes.each_ref().map(|h| h.hp));
            let mut last = None;
            for _ in 0..2 {
                assert_eq!(cost(&w, Ware::Cake), 30);
                (0..2).for_each(|n| throw(&mut w, who[n], stomp[n]));
                // 몫을 다 던졌으면 더 맞혀도 꿈쩍하지 않는다.
                throw(&mut w, who[0], false);
                let throws = trick(&w).dice.throws.map(|t| t.unwrap());
                assert_eq!(throws.map(|t| t.0), who);
                assert!(last.replace(throws).is_none_or(|t| t == throws));
                assert!((&w.party, w.heroes.each_ref().map(|h| h.hp)) == (&before.0, before.1));
                let best = throws[0].1.max(throws[1].1);
                assert_eq!(cost(&w, Ware::Cake), if best == 20 { 18 } else { 24 });
                for _ in 0..2 {
                    w.depart(Place::Shop, 0);
                    run(&mut w, LIGHT.done + 2, [IDLE; 2]);
                }
                look_round(&mut w);
            }
            (0..2).for_each(|n| throw(&mut w, who[n], stomp[n]));
            (w.party.purse, w.players[1 - who[0]]) = (60, None);
            let asked = cost(&w, Ware::Basket);
            take(&mut w, Ware::Basket);
            assert!(w.party.has(Ware::Basket) && w.party.purse == 60 - asked && asked < 15, "{asked}");
            assert!(cost(&w, Ware::Cake) == 30 && trick(&w).dice.throws == [None; 2] && w.party.deals.is_empty());
        }
    }

    /// 둘이면 한 사람이 두 번 던지지 못한다. 굴러온 주사위는 다치게 하지 않고 사람을 밀어낸다.
    #[test]
    fn a_rolling_die_shoves_but_never_hurts_or_traps() {
        let mut w = visit(Place::Hub, 2, 0);
        throw(&mut w, 0, false);
        throw(&mut w, 0, false);
        assert!(trick(&w).dice.throws[1].is_none());
        let hp = w.heroes.each_ref().map(|h| h.hp);
        w.players[0].as_mut().unwrap().seat(PIT + v(0.5, RADIUS - SUNK, 1.2), Vec3::NEG_Z);
        assert!(w.throw(1));
        for _ in 0..ROLL + 60 {
            w.step([IDLE; 2]);
            let p = w.players[0].as_ref().unwrap();
            assert!(p.active() && p.pos.y > -SUNK && w.heroes.each_ref().map(|h| h.hp) == hp);
        }
        let at = die(&trick(&w).dice).0;
        assert!(w.level.blocks.iter().any(|b| b.half == Vec3::splat(DIE) && b.center == at));
        let p = w.players[0].as_ref().unwrap();
        assert!((p.pos - at).with_y(0.0).length() > DIE + RADIUS - 0.1 || p.pos.y > at.y + DIE, "{}", p.pos);
    }

    /// 고리 안에서 `keys`를 `ticks`동안 누른다. 혼자면 짝의 열쇠를 한 번 눌러 걸어 둔다.
    fn hold(w: &mut World, keys: [bool; 2], ticks: u32) {
        let alone = w.solo().then(|| usize::from(w.players[0].is_none()));
        for t in 0..ticks {
            let mut inputs = keys.map(|spell| Input { spell, ..IDLE });
            if let Some(i) = alone {
                let hooked = trick(w).hand.latch[1 - i];
                inputs[i] = Input { spell: keys[i], other: t % 2 == 1 && hooked != keys[1 - i], ..IDLE };
                inputs[1 - i] = IDLE;
            }
            w.step(inputs);
        }
    }

    fn at_keys(players: usize, alone: usize) -> World {
        let mut w = visit(Place::Clock, players, alone);
        for (p, side) in w.players.iter_mut().zip([-1.4, 1.4]) {
            p.iter_mut().for_each(|p| p.seat(KEYS + v(side, RADIUS, 0.4), Vec3::NEG_Z));
        }
        // 덧문이 막 열린 때부터 센다.
        while !(trick(&w).hand.shut == 0 && trick(&w).hand.drop < 0.01) {
            w.step([IDLE; 2]);
        }
        w
    }

    /// 누구 혼자서도, 둘이서도 바늘을 잡아 깎는다. 놓기 전에는 제값이고, 깎은 값은 물건 하나에만 듣는다.
    #[test]
    fn the_hand_is_caught_alone_and_together() {
        for (players, alone) in [(1, 0), (1, 1), (2, 0)] {
            let mut w = at_keys(players, alone);
            w.party.purse = 60;
            run(&mut w, 200, [IDLE; 2]);
            assert!(cost(&w, Ware::Cake) == 30 && trick(&w).hand.off() > 20);
            hold(&mut w, [true; 2], TIGHT + 8);
            assert!(trick(&w).hand.grip >= TIGHT && cost(&w, Ware::Cake) == 30, "{players} {alone} {:?}", trick(&w).hand);
            hold(&mut w, [false; 2], 4);
            let off = trick(&w).off;
            assert!((20..=30).contains(&off), "{off}");
            run(&mut w, 600, [IDLE; 2]);
            assert_eq!(trick(&w).off, off, "새긴 값은 기다린다");
            let asked = cost(&w, Ware::Cake);
            assert_eq!(asked, (30 * (100 - off)).div_ceil(100));
            take(&mut w, Ware::Cake);
            assert!(w.party.wares.contains(&Ware::Cake) && w.party.purse == 60 - asked && cost(&w, Ware::Cake) == 30, "{asked}");
        }
    }

    /// 앞 열쇠는 재촉하고 뒤 열쇠는 되돌린다. 바닥에 닿으면 덧문이 닫혔다가 제값에서 다시 시작하고, 잃는 것은 없다.
    #[test]
    fn each_key_moves_the_hand_and_the_shutter_costs_nothing() {
        for (players, alone) in [(1, 0), (1, 1), (2, 0)] {
            let mut w = at_keys(players, alone);
            let before = (w.party.clone(), w.heroes.each_ref().map(|h| h.hp));
            hold(&mut w, [true, false], 60);
            let fast = trick(&w).hand.drop;
            assert!(fast > 0.4 && fast < 0.55, "{fast}");
            hold(&mut w, [false, true], 40);
            assert!(trick(&w).hand.drop < fast - 0.2);
            hold(&mut w, [true; 2], TIGHT - 10);
            hold(&mut w, [false; 2], 5);
            assert_eq!(trick(&w).off, 0, "물리기 전에 놓으면 새기지 못한다");
            while trick(&w).hand.shut == 0 {
                hold(&mut w, [true, false], 2);
            }
            assert!(trick(&w).off == 0 && cost(&w, Ware::Cake) == 30);
            hold(&mut w, [false; 2], SHUTTER + 2);
            assert!(trick(&w).hand.shut == 0 && trick(&w).hand.drop < 0.1);
            assert!((&w.party, w.heroes.each_ref().map(|h| h.hp)) == (&before.0, before.1));
        }
    }

    /// 둘 다 나갔다가 가게 안에서 다시 들어와도 벽 뒤가 아니라 문 앞에 서고, 짝도 그 곁에 선다.
    #[test]
    fn coming_back_inside_a_shop_starts_at_its_door() {
        for place in [Place::Hub, Place::Garden, Place::Clock] {
            for first in 0..2 {
                let mut w = visit(place, 2, 0);
                w.leave(0);
                w.leave(1);
                w.join(first);
                w.join(1 - first);
                look_round(&mut w);
                run(&mut w, 60, [IDLE; 2]);
                let door = w.level.floor.as_ref().unwrap().doors[0].pos;
                for p in w.players.iter().flatten() {
                    assert!((p.pos - door).with_y(0.0).length() < 3.2 && (p.pos.y - RADIUS).abs() < 0.1, "{place:?} {first} {}", p.pos);
                }
            }
        }
    }

    /// 문으로 막 들어서서 인사하는 동안, 말하는 이마다 얼굴이 알아볼 만한 거리에서 보인다.
    #[test]
    fn a_greeting_shows_every_speaker_from_a_fair_distance() {
        for place in [Place::Hub, Place::Garden, Place::Clock] {
            for players in [1, 2] {
                let mut w = visit(place, players, 0);
                w.told = vec![Scene::Start];
                w.story = true;
                let mut lines = 0;
                w.step([IDLE; 2]);
                assert_eq!(w.talk.as_ref().map(|t| t.scene), Some(Scene::Meet(place)));
                while let Some(who) = w.talk.as_ref().map(|t| t.line().who) {
                    run(&mut w, 30, [IDLE; 2]);
                    let pose = w.cinema(1.0).unwrap();
                    let far = pose.eye.distance(pose.target);
                    assert!(far > 3.0, "{place:?} {players} {who:?} {far} {}", pose.eye);
                    lines += 1;
                    let line = w.talk.as_ref().map(|t| t.line().text);
                    while w.talk.is_some() && w.talk.as_ref().map(|t| t.line().text) == line {
                        w.step([Input { jump: w.talk.as_ref().unwrap().ticks % 2 == 0, ..IDLE }, IDLE]);
                    }
                }
                assert!(lines > 5);
            }
        }
    }

    /// 새 가게에서도 놀지 않고 제값에 모두 살 수 있고, 물건과 문과 주인의 자리가 겹치지 않는다.
    #[test]
    fn list_price_and_every_spot_work_in_the_new_shops() {
        for (place, wares) in [(Place::Hub, [(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Basket, 15), (Ware::Cake, 30)]), (Place::Clock, [(Ware::Basket, 15), (Ware::Cake, 30), (Ware::Weapon(FAN), 6), (Ware::Weapon(HOPPER), 8)])] {
            let mut w = visit(place, 1, 0);
            let floor = w.level.floor.clone().unwrap();
            for (ware, price) in wares {
                w.party.purse = price;
                assert_eq!(cost(&w, ware), price);
                take(&mut w, ware);
                assert!(w.party.purse == 0 && (ware == Ware::Cake || w.party.has(ware)), "{place:?} {ware:?} {}", w.party.purse);
            }
            w.story = true;
            let p = floor.folks[0].pos + v(0.0, RADIUS, 1.5);
            assert!(w.level.door(p).is_none() && w.neighbor(p).is_some(), "{place:?}");
        }
    }

    #[test]
    fn someone_who_joins_or_faints_in_the_shop_comes_out_too() {
        let mut w = at_door(Place::Garden, 1);
        w.step([PRESS, IDLE]);
        run(&mut w, LIGHT.done + 2, [IDLE; 2]);
        w.join(1);
        run(&mut w, 5, [IDLE; 2]);
        let exit = shop_door(&w).unwrap().pos;
        w.players[0].as_mut().unwrap().seat(exit + Vec3::new(0.0, RADIUS, 1.2), Vec3::Z);
        run(&mut w, 5, [IDLE; 2]);
        w.step([PRESS, IDLE]);
        run(&mut w, LIGHT.done + 5, [IDLE; 2]);
        assert_eq!(w.place(), Place::Garden);
        assert!(w.players.iter().flatten().filter(|p| p.active()).count() == 2);
    }
}
