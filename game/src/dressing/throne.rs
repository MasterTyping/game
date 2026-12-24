//! 무지개 옥좌의 소품. 손님을 맞으려고 차려 놓았지만 쓴 흔적이 없다. 무대에는 벽 밑에만 놓는다.

use glam::Vec3;

use super::{Spot, Spots, heart};
use crate::models::prop;
use crate::render::Instance;
use crate::shapes::Shape::*;

/// 이보다 낮은 담 밑에는 구름만 깐다.
const SILL: f32 = 1.3;

pub fn dress(out: &mut Vec<Instance>, spots: &Spots) {
    let mut last: Option<Vec3> = None;
    let mut n = 0;
    for s in &spots.feet {
        // 북쪽 난간 앞은 높아도 아무도 가리지 않지만, 무대에서는 뒤의 옥좌가 보여야 한다.
        let low = s.high < SILL && (s.out != Vec3::Z || !spots.stage.is_empty());
        if last.is_some_and(|at| at.distance(s.at) < 2.6) {
            continue;
        }
        last = Some(s.at);
        let at = s.at + s.out * 0.45;
        if low {
            prop(out, CloudTuft, at, s.spin(), 0.6 + s.roll(2) * 0.4);
            continue;
        }
        heart::put(out, [Candelabra, GildedUrn, MusicBox, GildedUrn][n % 4], at, s.turn(), [1.0, 0.95, 1.1, 0.95][n % 4]);
        n += 1;
    }
    // 무대로 가는 길에 흩어진 악보
    let scattered = |s: &&Spot| s.luck < 0.06 && s.at.z.abs() > 2.0;
    spots.ground.iter().filter(scattered).for_each(|s| heart::sheets(out, s));
}
