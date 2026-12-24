//! 무지개 옥좌의 소품. 손님을 맞으려고 차려 놓았지만 쓴 흔적이 없다. 무대에는 벽 밑에만 놓는다.

use glam::Vec3;

use super::{Spot, Spots, alike, heart};
use crate::models::prop;
use crate::render::Instance;
use crate::shapes::Shape::*;

/// 이보다 낮은 담 밑에는 초만 세운다.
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
            heart::candles(out, at, s);
            continue;
        }
        let kinds = [(Candelabra, 1.0), (GildedUrn, 0.95), (Reliquary, 1.1), (KnightBust, 0.95), (Brazier, 1.1)];
        match (0..5).map(|k| (n + k) % 5).find(|k| !alike(out, kinds[*k].0, at)) {
            Some(k) => {
                heart::put(out, kinds[k].0, at, s.turn(), kinds[k].1);
                n = k + 1;
            }
            None => heart::candles(out, at, s),
        }
    }
    // 무대로 가는 길에 흩어진 악보
    let scattered = |s: &&Spot| s.luck < 0.06 && s.at.z.abs() > 2.0;
    spots.ground.iter().filter(scattered).for_each(|s| prop(out, Pages, s.at, s.spin(), 1.0));
}
