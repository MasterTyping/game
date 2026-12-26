//! 뒤집히는 방: 네 칸으로 나뉜 커다란 방 하나가 갱에 매달려 있다. 같은 방을 세 번 지나 꼭대기까지 오른다.
//!
//! 한쪽 바닥을 찍으면 방이 통째로 구른다. 구르는 쪽의 칸은 내려가고 반대쪽 칸은 솟는다. 톱니에 걸면 아래 칸의 바닥은 동쪽 윗길로, 위 칸의 바닥은 서쪽 윗길로 비탈이 된다.
//! 꼭대기의 문은 방을 양쪽 톱니에 한 번씩 걸어야 열린다. 한 번 건 등은 꺼지지 않는다.

use glam::Vec3;

use super::layout::{PIT, SHAFT, SPANS, TUMBLE, blade, coins, unseen};
use super::slam::{self, Hang, Kind};
use crate::camera::{Pose, Shot, View, Way};
use crate::level::{EnemyKind, Level, Look};

pub const HALF: f32 = 15.0;
pub const AT: Vec3 = Vec3::new(SHAFT + 38.0, 25.0, -1.0);
/// 방의 북쪽과 남쪽 끝.
pub const DEEP: [f32; 2] = [-6.6, 5.5];
/// 통의 남쪽을 따라 난 난간길이 시작하는 z.
pub const FACE: f32 = AT.z + slam::DEEP[1] + 0.3;
/// 굴대에서 바닥쇠까지. 찍은 칸이 가라앉아도 앞의 난간길로 뛰어오를 만큼 가깝다.
pub const STRIKE: f32 = 4.5;
/// 난간길의 높이: 아래 칸 앞, 동쪽 윗길, 위 칸 앞, 서쪽 윗길, 굴뚝 위, 꼭대기.
pub const LOW: f32 = AT.y - HALF;
pub const EAST: f32 = 18.8;
pub const MIDDLE: f32 = 25.2;
pub const WEST: f32 = 31.8;
pub const NEST: f32 = 44.0;
pub const PEAK: f32 = 50.0;
/// 앞에 난 난간길들: x의 범위와 높이.
pub const WALKS: [([f32; 2], f32); 5] = [([20.6, 51.0], LOW), ([57.6, 62.0], EAST), ([24.0, 62.0], MIDDLE), ([15.4, 25.8], WEST), ([22.0, 74.0], PEAK)];
/// 동쪽과 서쪽 벽에 붙은 층계참과 디딤돌: x의 범위, 밑면과 윗면.
pub const STONES: [([f32; 2], [f32; 2]); 11] = [
    ([9.0, 14.0], [0.0, 2.7]),
    ([14.0, 17.8], [0.0, 5.4]),
    ([17.4, 20.6], [6.6, 8.0]),
    ([62.0, 74.0], [EAST - 1.6, EAST]),
    ([69.0, 74.0], [EAST, 22.0]),
    ([62.0, 67.0], [MIDDLE - 1.0, MIDDLE]),
    ([2.0, 15.4], [WEST - 1.6, WEST]),
    ([8.6, 22.0], [NEST - 1.0, NEST]),
    ([16.4, 22.0], [NEST, 47.0]),
    // 꼭대기 난간길을 받친 받침돌. 그 밑으로 빠져나가지 못한다.
    ([22.0, 23.0], [NEST, PEAK - 1.0]),
    ([22.0, 74.0], [PEAK - 1.0, PEAK]),
];

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(SHAFT + x, y, z);
    let [north, south] = DEEP;
    let [west, east] = SPANS[2];
    for (from, to) in [((west - 1.0, north), (west, south)), ((east, north), (east + 1.0, south)), ((west - 1.0, north - 1.0), (east + 1.0, north)), ((west - 1.0, south), (east + 1.0, south + 1.0))] {
        unseen(l, Vec3::new(from.0, PIT, from.1), Vec3::new(to.0, 70.0, to.1));
    }
    // 둘째 디딤돌에서 끝난다. 그 너머에 바닥이 남으면 떨어진 사람이 두 길 높이의 벽 밑에서 되살아난다.
    l.ground([west, west + 17.8], DEEP);
    // 셋째 디딤돌은 통이 스치지 않게 앞쪽에만 있다.
    for (n, ([a, b], [low, high])) in STONES.into_iter().enumerate() {
        l.wall(v(a, low, if n == 2 { FACE } else { north }), v(b, high, south), Look::Stage);
    }
    for ([a, b], y) in WALKS {
        l.wall(v(a, y - 0.6, FACE), v(b, y, if y == MIDDLE { 4.4 } else { south }), Look::Stage);
    }
    slam::hang(l, Hang { at: AT, half: HALF, kind: Kind::Wheel, open: None, group: TUMBLE, ledge: None, refuge: v(36.0, LOW, 3.4) });
    // 서쪽 윗길에서 꼭대기까지는 거친 돌 사이를 차고 오른다.
    l.wall(v(8.8, WEST + 3.2, north), v(9.6, NEST - 1.0, south), Look::Stage);
    l.rough(SHAFT + 4.0, 1.0, [WEST, NEST], DEEP);
    l.rough(SHAFT + 8.6, -1.0, [WEST + 3.2, NEST - 1.0], DEEP);
    l.wall(v(0.0, WEST, north), v(3.8, NEST + 6.0, south), Look::Stage);
    unseen(l, v(0.0, NEST + 6.0, north), v(3.8, 70.0, south));

    l.add_enemy(EnemyKind::Spiky, v(12.0, NEST + 0.6, 1.0), Vec3::X * 0.5);
    l.add_enemy(EnemyKind::Chaser, v(40.0, PEAK + 0.6, 1.0), Vec3::X);
    blade(l, v(50.0, PEAK + 0.9, -5.4), v(50.0, PEAK + 0.9, 4.4), 4.0, 0.0, 0.9);
    for (at, big) in [(v(4.0, 0.8, -4.0), false), (v(49.6, LOW + 0.8, 3.6), true), (v(65.0, EAST + 0.8, -4.4), false), (v(26.0, MIDDLE + 0.8, 3.0), true), (v(68.0, PEAK + 0.8, 3.0), true)] {
        l.add_fruit(at, big);
    }
    for (from, step, count) in [
        (v(11.5, 3.4, 0.0), Vec3::new(4.2, 2.7, 0.0), 2),
        (v(26.0, LOW + 0.7, 3.4), Vec3::X * 5.0, 5),
        (v(71.5, 23.0, 1.0), Vec3::Z * 1.5, 2),
        (v(58.0, MIDDLE + 0.7, 3.0), Vec3::X * -4.5, 4),
        (v(6.1, 35.0, 0.0), Vec3::Y * 3.0, 3),
        (v(30.0, PEAK + 0.7, 0.0), Vec3::X * 2.2, 3),
    ] {
        coins(l, from, step, count);
    }
    l.floor_mut().camps.extend([v(4.0, 0.0, 2.0), v(30.0, LOW, 3.2), v(65.0, EAST, 1.0), v(12.0, WEST, 2.0), v(27.0, PEAK, 2.0)]);
    // 방은 돌고 화면은 멎어 있다. 옆에서 자른 단면으로 네 칸을 함께 본다.
    let shot = Shot { back: 24.0, up: 3.0, ahead: 0.0, aim: 3.2, lens: 55.0, solid: false };
    l.both(v(-1.0, -20.0, north - 1.0), v(77.0, 72.0, south + 1.0), View::Chase { way: Way::Line(Vec3::NEG_Z), shot });
    l.floor_mut().reveals.push((2, View::Fixed(Pose { lens: 66.0, ..Pose::new(v(38.0, 27.0, 46.0), v(38.0, 25.0, 0.0)) })));
    l.casting(2);
}
