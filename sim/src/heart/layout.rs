//! 성의 심장의 배치. 방마다 서쪽 끝을 0으로 잡고 적는다.
//!
//! 부서진 앞마당 | 세 원소의 홀 | 뒤집히는 방 | 거꾸로 선 성 | 갈라진 고리 | 모형 성 | 눈의 둘레 | 돌아가는 길 | 원소 도둑의 무대

use glam::{Quat, Vec3};

use super::{arms, court, eye, isles, model, slam, tumble, upside, way, well};
use crate::camera::{Shot, View, Way};
use crate::castle::{Blade, DOOR_HEIGHT, Drop, Place};
use crate::level::{Block, Hook, Level, Look};
use crate::rooms::slide;
use crate::rpg::Element;

/// 방마다 서쪽 끝.
pub const COURT: f32 = 0.0;
pub const HALL: f32 = 154.0;
pub const SHAFT: f32 = 320.0;
pub const INVERT: f32 = 438.0;
pub const RING: f32 = 648.0;
pub const MEMORY: f32 = 758.0;
pub const EYE: f32 = 925.0;
pub const WAY: f32 = 1019.0;
pub const ARENA: f32 = 1491.0;
pub(super) const SPANS: [[f32; 2]; 9] = [
    [COURT, COURT + 112.0],
    [HALL, HALL + 124.0],
    [SHAFT, SHAFT + 76.0],
    [INVERT, INVERT + 168.0],
    [RING, RING + 68.0],
    [MEMORY, MEMORY + 125.0],
    [EYE, EYE + 52.0],
    [WAY, WAY + 430.0],
    [ARENA, ARENA + isles::WIDE],
];
pub(super) const SKY: f32 = 60.0;
/// 허공의 벽이 시작되는 높이.
pub(super) const PIT: f32 = -14.0;
/// 앞마당에서 남쪽으로 떨어져 나간 뜰의 끝.
pub const YARDS_END: f32 = 30.0;
pub(super) const DEEP: [f32; 2] = [-8.0, 8.0];

/// 앞마당의 숨은 다락과 위 테라스.
pub(super) const LOFT: f32 = 8.0;
pub const TERRACE: f32 = 12.6;
/// 구르는 방을 둘러싼 둑과 다리의 높이, 방의 굴대, 굴러도 닿지 않는 동쪽과 서쪽의 둑. 바닥의 끝이 들리면 `TERRACE`보다 조금 높다.
pub const BANK: f32 = 7.0;
pub const AXLE: Vec3 = Vec3::new(COURT + 91.0, BANK + slam::HALF, -1.0);
pub const STUMP: [f32; 2] = [75.2, 106.8];
/// 구르는 방을 통째로 담는 화면.
pub(super) const WHOLE: View = View::Chase { way: Way::Line(Vec3::new(0.2146, 0.0, -0.9767)), shot: Shot { back: 23.0, up: 4.0, ahead: 0.0, aim: 5.5, lens: 55.0, solid: false } };
/// 거꾸로 선 성의 윗길.
pub const EAVES: f32 = 22.0;
/// 눈의 둘레에서 처음 선 높이와 예배당마다 내려가는 높이.
pub const TOP: f32 = 56.0;
pub const FALL: f32 = 10.5;

// 스위치의 번호. 같은 색으로 그린다.
/// 홀 북쪽의 국자에 물이 차 있다.
pub const LADLE: usize = 1;
pub const YARD: usize = 5;
pub(super) const LAMPS: usize = 6;
pub const WINDOW: usize = 7;
/// 고리의 빗장. 서쪽 첫째와 둘째, 동쪽 첫째와 둘째이고 저마다 반대쪽 발판이 연다.
pub(super) const MEET: usize = 12;
/// 구르는 방의 두 닻.
pub const SPIN: usize = 13;
/// 눈의 둘레에 매달린 여섯 예배당의 첫째. 차례로 여섯이다.
pub const EYES: usize = 14;
/// 뒤집히는 방. 양쪽 톱니에 한 번씩 걸면 꼭대기의 문이 열린다.
pub const TUMBLE: usize = 20;
/// 앞마당의 널. 누우면 문루의 쇠창살이 오른다.
pub const LIST: usize = 21;

pub(crate) fn level() -> Level {
    let mut l = Level::rooms(Place::Heart, &SPANS, isles::EXIT);
    let v = Vec3::new;
    court::build(&mut l);
    arms::build(&mut l);
    tumble::build(&mut l);
    upside::build(&mut l);
    well::build(&mut l);
    model::build(&mut l, 5);
    eye::build(&mut l);
    way::build(&mut l);
    isles::build(&mut l, isles::CENTER, 1.9);
    for (from, to, group) in [
        ((v(COURT + 29.0, TERRACE, -6.9), Vec3::Z), (v(HALL + 70.5, 0.0, -9.0), Vec3::Z), Some(YARD)),
        ((v(HALL + 53.5, 0.0, -9.0), Vec3::Z), (v(SHAFT + 5.0, 0.0, -5.4), Vec3::Z), Some(LAMPS)),
        ((v(SHAFT + 66.0, tumble::PEAK, -5.4), Vec3::Z), (v(INVERT + 5.0, EAVES, -4.6), Vec3::Z), Some(TUMBLE)),
        ((v(INVERT + 6.0, 0.0, -4.6), Vec3::Z), (v(RING + 34.0, well::LEVEL, 23.4), Vec3::Z), None),
        ((v(RING + 34.0, well::LEVEL, -32.6), Vec3::Z), (model::STUDIES[0] + Vec3::NEG_Z * 13.2, Vec3::Z), Some(MEET)),
        ((model::STUDIES[1] + Vec3::NEG_Z * 13.2, Vec3::Z), (v(EYE + 2.4, TOP, -4.6), Vec3::Z), Some(model::ACROSS)),
        ((v(EYE + 47.6, 0.0, -4.6), Vec3::Z), (v(WAY + 5.0, 14.0, -6.6), Vec3::Z), Some(EYES + eye::COUNT - 1)),
        ((v(WAY + 427.6, way::BASE, 0.0), Vec3::NEG_X), (isles::DOOR, Vec3::X), None),
    ] {
        l.passage([from, to], None, group);
    }
    l
}

/// 보이지 않는 벽.
pub(super) fn unseen(l: &mut Level, from: Vec3, to: Vec3) {
    l.wall(from, to, Look::Unseen);
}

/// 윗면이 `y`인 떠 있는 바닥. 밑에 바위가 매달린다.
pub(super) fn isle(l: &mut Level, [west, east]: [f32; 2], [north, south]: [f32; 2], y: f32) {
    let (wide, deep) = (east - west, south - north);
    let center = Vec3::new((west + east) / 2.0, y - 0.5, (north + south) / 2.0);
    let (half, turn) = if wide > deep { (Vec3::new(deep / 2.0, 0.5, wide / 2.0), -std::f32::consts::FRAC_PI_2) } else { (Vec3::new(wide / 2.0, 0.5, deep / 2.0), 0.0) };
    l.blocks.push(Block { center, half, rot: Quat::from_rotation_y(turn), look: Look::Floor });
}

/// `foot`을 가운데로 길을 막는 수정 커튼. `along`은 지나가는 쪽이다.
pub(super) fn curtain(l: &mut Level, foot: Vec3, along: Vec3, [wide, high]: [f32; 2]) {
    l.blocks.push(Block {
        center: foot + Vec3::Y * high / 2.0,
        half: Vec3::new(wide / 2.0, high / 2.0, 0.4),
        rot: if along.x != 0.0 { Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY },
        look: Look::Crystal,
    });
}

/// 문을 막은 봉인.
pub(super) fn sealed(l: &mut Level, x: f32, y: f32, z: f32, element: Element) {
    l.seal(Vec3::new(x - 0.7, y, z - 2.0), Vec3::new(x + 0.7, y + DOOR_HEIGHT, z + 2.0), element);
}

/// 윗면 가운데가 `top`인 발판으로 자랄 씨앗.
pub(super) fn seed(l: &mut Level, top: Vec3) {
    l.seal(top - Vec3::new(1.2, 0.7, 1.2), top + Vec3::new(1.2, 0.0, 1.2), Element::Water);
}

pub(super) fn blade(l: &mut Level, from: Vec3, to: Vec3, seconds: f32, phase: f32, radius: f32) {
    l.floor_mut().blades.push(Blade { from, to, period: (seconds * 60.0) as u32, phase, radius, lamp: None, frost: Default::default() });
}

/// 되풀이해 떨어지는 돌.
pub(super) fn stone(l: &mut Level, top: Vec3, floor: f32, late: u32) {
    l.floor_mut().drops.push(Drop { top, floor, period: 200, late: late % 200, lamp: false, when: None, on: false, frost: Default::default() });
}

pub(super) fn hook(l: &mut Level, pos: Vec3, group: Option<usize>) {
    l.hooks.push(Hook { pos, group });
}

/// 첫 자리와 다음 동전까지의 걸음.
pub(super) fn coins(l: &mut Level, from: Vec3, step: Vec3, count: usize) {
    l.floor_mut().coins.extend((0..count).map(|i| from + step * i as f32));
}

/// 매달린 탑 밑동. 옛 탑에서 떨어져 나온 네모난 방 하나가 구덩이 위에 굴대로 걸려 있다. 비탈의 끝이 `TERRACE`에 닿는다.
pub(super) fn stump(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(COURT + x, y, z);
    let [west, east] = STUMP;
    let ([north, south], face) = (DEEP, AXLE.z + slam::DEEP[1] + 0.3);
    // 양쪽의 둑과, 통의 남쪽을 따라 이은 다리. 가운데는 바깥쪽이 떨어져 나갔다.
    for [from, to] in [
        [v(70.0, -14.0, north), v(west, BANK, south)],
        [v(west, BANK - 1.0, face), v(84.0, BANK, south)],
        [v(84.0, BANK - 1.0, face), v(99.0, BANK, south - 1.6)],
        [v(99.0, BANK - 1.0, face), v(east, BANK, south)],
        [v(east, -14.0, north), v(112.0, BANK, south)],
        // 비탈의 끝에서 옆으로 내려서는 윗길. 서쪽은 테라스로 돌아가고 동쪽은 막다른 발코니다.
        [v(68.0, TERRACE - 0.7, -1.0), v(73.0, TERRACE, 6.0)],
        [v(73.0, TERRACE - 0.7, face), v(78.0, TERRACE, 6.0)],
        [v(104.0, TERRACE - 0.7, face), v(112.0, TERRACE, 6.0)],
    ] {
        l.wall(from, to, Look::Stage);
    }
    let ledge = Some([v(68.0, TERRACE, face - 0.15), v(78.5, TERRACE + 2.0, 6.5)]);
    slam::hang(l, slam::Hang { at: AXLE, half: slam::HALF, kind: slam::Kind::Catch { both: false }, open: None, group: YARD, ledge, refuge: v(79.5, BANK, 5.6) });
    slam::wind(l, 0);
    // 톱니에 걸리면 오르는 쇠창살. 비탈의 끝에서 바로 보인다.
    let bars = l.wall(v(66.8, TERRACE, DEEP[0]), v(67.2, TERRACE + 6.0, -1.0), Look::Gate(YARD));
    slide(l, YARD, bars, Vec3::Y * 6.2, true);
    unseen(l, v(66.8, TERRACE + 6.0, DEEP[0]), v(67.2, SKY, -1.0));
    unseen(l, v(66.8, TERRACE - 0.7, -1.0), v(67.2, SKY, south));
    // 놀이를 멈추지 않고, 들린 비탈과 오르는 창살을 한 화면에 담는다.
    l.beat(YARD, 80, View::track([v(86.0, 20.0, 27.0), v(80.0, 19.0, 26.0)], [v(84.0, 12.0, 0.0), v(78.0, 12.5, 0.0)]));
    l.casting(0);
}
