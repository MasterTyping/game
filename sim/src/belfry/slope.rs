//! 방5의 내리막(구역 4, y 44 → 9). 덧문에서 시작해 탑을 315도 감아 내려오는 비탈 회랑의 지붕 길이다. 길은 `LINE` 하나이고 모든 것을 거기서 잰 거리로 둔다.
// shortcut: 끊긴 데 셋만 있고 쫓는 종과 천창과 걸쇠가 없다, 내리막을 지을 때 더한다

use std::sync::LazyLock;

use glam::Vec3;

use super::{CROWN, IN, LOOP, PEAL, SPANS, UPPER, cross, polar, spot};
use crate::camera::{Shot, nearest};
use crate::level::{Level, Look};
use crate::roof::board;
use crate::{Input, World};

/// 길의 반폭.
pub const HALF: f32 = 3.2;
/// 길이 벽을 넘는 각과, 난간이 비는 각의 반폭.
pub const SHUTTER: f32 = 11.0;
pub const OPEN: f32 = 14.0;
/// 내려앉아 뛰어 건너는 데. 길에서 잰 거리다.
pub const GAPS: [[f32; 2]; 3] = [[30.0, 35.0], [88.0, 93.0], [140.0, 145.0]];
pub(crate) const LINE_FROM: f32 = RADII[0][1];

/// 각마다의 반지름과 높이. 사이는 매끄럽게 잇는다.
const RADII: [[f32; 2]; 13] = [[0.0, 17.0], [12.0, 22.0], [28.0, 30.0], [60.0, 36.0], [95.0, 31.0], [130.0, 33.0], [165.0, 38.5], [200.0, 37.0], [235.0, 31.0], [265.0, 32.5], [290.0, 30.0], [306.0, 25.5], [315.0, 21.0]];
const RISE: [[f32; 2]; 12] = [[0.0, CROWN], [14.0, 43.4], [40.0, 38.0], [62.0, 35.5], [95.0, 30.0], [120.0, 28.0], [155.0, 22.5], [180.0, 20.5], [215.0, 15.5], [245.0, 13.2], [280.0, 9.8], [315.0, 9.0]];

/// 매듭 사이를 기울기까지 이어 읽는다.
fn read(knots: &[[f32; 2]], x: f32) -> f32 {
    let last = knots.len() - 1;
    let tilt = |n: usize| { let (a, b) = (knots[n.saturating_sub(1)], knots[(n + 1).min(last)]); (b[1] - a[1]) / (b[0] - a[0]) };
    let n = knots.partition_point(|k| k[0] < x).clamp(1, last) - 1;
    let ([x0, y0], [x1, y1]) = (knots[n], knots[n + 1]);
    let (d, t) = (x1 - x0, ((x - x0) / (x1 - x0)).clamp(0.0, 1.0));
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * d * tilt(n) + (3.0 * t2 - 2.0 * t3) * y1 + (t3 - t2) * d * tilt(n + 1)
}

/// 덧문에서 윗문까지. 점 사이는 1.2m 안팎이다.
pub static LINE: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let fine: Vec<Vec3> = (0..=1200).map(|k| { let a = UPPER[0] * k as f32 / 1200.0; spot(PEAL, read(&RADII, a), a, read(&RISE, a)) }).collect();
    let mut line = vec![fine[0]];
    for p in &fine {
        if p.distance(line[line.len() - 1]) >= 1.2 {
            line.push(*p);
        }
    }
    line.push(fine[1200]);
    line
});

pub fn length() -> f32 {
    LINE.windows(2).map(|p| p[0].distance(p[1])).sum()
}

/// 길에서 잰 거리 `s`에서 오른쪽으로 `side`만큼 비킨 자리.
pub fn at(s: f32, side: f32) -> Vec3 {
    let mut left = s.max(0.0);
    for pair in LINE.windows(2) {
        let long = pair[0].distance(pair[1]);
        if left <= long {
            return pair[0].lerp(pair[1], left / long) + (pair[1] - pair[0]).with_y(0.0).normalize().cross(Vec3::Y) * side;
        }
        left -= long;
    }
    LINE[LINE.len() - 1]
}

/// 지붕을 이루는 널마다의 두 끝. 끊긴 데는 비었다.
pub fn boards() -> impl Iterator<Item = [Vec3; 2]> {
    let mut far = 0.0;
    LINE.windows(2).filter_map(move |p| {
        let from = far;
        far += p[0].distance(p[1]);
        let middle = (from + far) / 2.0;
        (!GAPS.iter().any(|g| (g[0]..g[1]).contains(&middle))).then_some([p[0], p[1]])
    })
}

/// 탑 바깥의 지붕 위에 있는 사람 밑의 길 높이.
pub(crate) fn under(p: Vec3) -> Option<f32> {
    let [r, _] = polar(PEAL, p);
    (r > 20.0 && r < 60.0 && p.x > SPANS[PEAL][0] - 1.0).then(|| nearest(&LINE, p).1.y)
}

pub(crate) const SHOT: Shot = Shot { back: 10.0, up: 5.2, ahead: 7.0, aim: 0.8, lens: 66.0, ..IN };

pub(crate) fn camps() -> Vec<Vec3> {
    [52.0, 110.0, 150.0].map(|s| at(s, 0.0)).into()
}

pub(crate) fn lanterns() -> Vec<Vec3> {
    [51.0, 109.0, 149.0].map(|s| at(s, 2.8)).into()
}

pub(crate) fn lamps() -> Vec<Vec3> {
    vec![at(length() - 1.5, 2.6), at(length() - 1.5, -2.6)]
}

pub(crate) fn level(l: &mut Level) {
    for ends in boards() {
        board(l, ends, HALF, 0.25, Look::Stage);
    }
}

pub(crate) fn step(w: &mut World) {
    cross(w, LOOP);
}

pub(crate) fn bot(_: &World, _: usize) -> Option<Input> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 내려가기만 하고, 덧문에서 시작해 윗문의 턱에서 끝난다.
    #[test]
    fn the_line_only_goes_down() {
        assert!(LINE.windows(2).all(|p| p[1].y <= p[0].y + 1e-3));
        assert!((length() - 195.0).abs() < 2.0, "{}", length());
        assert!(LINE[0].distance(spot(PEAL, 17.0, 0.0, CROWN)) < 0.1 && LINE[LINE.len() - 1].distance(spot(PEAL, 21.0, UPPER[0], UPPER[1])) < 0.1);
    }
}
