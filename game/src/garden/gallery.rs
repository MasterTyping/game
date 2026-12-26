//! 극장 다음의 허공을 두른 큰 회랑과 그 앞을 건너는 땅길. 모형은 `assets/dressing/gallery.py`가 굽고, 자리는 모두 `sim::rooms`의 수에서 잰다.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Quat, Vec3, Vec3Swizzles};
use sim::castle::Place;
use sim::level::Level;
use sim::rooms::{BASTIONS, MID_SPANS, RINGS, SHELF, TOP_SPANS, TORN_SPANS, VIADUCT, gallery, lone_tower, wedges};

use crate::dressing::gothic;
use crate::models::{hex, instance};
use crate::render::{Instance, PLAIN};
use crate::shapes::Shape::{self, *};
use crate::theatre::{PROUD, stone};

/// 모형의 원점이 축에서 떨어진 거리.
const HOME: f32 = 40.0;

fn slice(out: &mut Vec<Instance>, shape: Shape, y: f32, [a, wide]: [f32; 2]) {
    let turn = Quat::from_rotation_y(a.to_radians());
    stone(out, shape, gallery(HOME, a, y), turn, Vec3::new(1.0, 1.0, wide / 10.0));
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let Some(floor) = &level.floor else { return };
    let paths: Vec<Vec3> = floor.currents.iter().skip(4).flat_map(|c| c.lines.iter().flat_map(|l| l.iter().step_by(3).copied())).collect();
    let [([inner, outer], y), ([_, rim], top)] = RINGS;
    for span in MID_SPANS {
        for at in wedges(span) {
            slice(out, GalleryMid, y, at);
            // 물길이 밑을 지나는 칸에는 홍예를 세우지 않아 부서진 밑이 드러난다.
            let foot = gallery(44.2, at[0], 0.0);
            if paths.iter().all(|p| p.y > y - 1.0 || (*p - foot).xz().length() > 6.5) && at[0] < 172.0 {
                slice(out, GalleryArch, y, at);
            }
        }
    }
    TOP_SPANS.into_iter().flat_map(wedges).for_each(|at| slice(out, GalleryTop, top, at));
    TOP_SPANS.into_iter().flat_map(wedges).for_each(|at| slice(out, GalleryWall, y, at));
    TORN_SPANS.into_iter().flat_map(wedges).for_each(|at| slice(out, GalleryTorn, y, at));
    for (n, at) in wedges([10.0, 170.0]).enumerate() {
        slice(out, [GalleryLow, GalleryBroken, GalleryHigh, GalleryHigh, GalleryBroken, GalleryHigh, GalleryHigh, GalleryLow, GalleryLow, GalleryBroken, GalleryHigh, GalleryHigh, GalleryBroken, GalleryHigh, GalleryHigh, GalleryHigh][n], y, at);
    }
    // 단이 끊긴 자리
    for (spans, [near, far], y) in [(&MID_SPANS[..], [inner, outer], y), (&TOP_SPANS[..], [outer, rim], top)] {
        for (a, back) in spans.iter().flat_map(|s| [(s[0], 0.0), (s[1], PI)]).filter(|s| s.0 < 170.0) {
            let turn = Quat::from_rotation_y(a.to_radians()) * Quat::from_rotation_y(back);
            stone(out, TierBreak, gallery((near + far) / 2.0, a, y), turn, Vec3::new((far - near) / 5.8, 1.0, 1.0));
        }
    }
    // 벽 밑의 촛대가 갈 길을 따라 이어지고, 달빛 두 줄기가 허공에 내린다.
    let candle = hex(gothic::style(Place::Garden).lamp);
    for (r, y, spots) in [(52.2, y, &[23.0, 38.0, 58.0, 78.0, 112.0, 124.0, 141.0, 150.0, 166.0][..]), (63.2, top, &[62.0, 78.5, 112.5, 128.0, 153.0, 168.0])] {
        spots.iter().for_each(|&a| gothic::candelabrum(out, gallery(r, a, y), Quat::from_rotation_y((a - 90.0).to_radians()), candle));
    }
    for (a, turn) in [(48.0, 0.9), (122.0, 2.2)] {
        stone(out, Orchestra, gallery(20.0, a, -17.0), Quat::from_rotation_y(turn), Vec3::splat(1.25));
    }
    let ([from, to], _, _) = SHELF;
    slice(out, GalleryShelf, y, [(from + to) / 2.0, 10.0]);

    for (n, at) in BASTIONS.into_iter().enumerate() {
        stone(out, GalleryBastion, at + Vec3::Y * PROUD, Quat::from_rotation_y(n as f32 * 2.0), Vec3::ONE);
    }
    // 공의 뜰: 두 둥근 바닥과 벽감, 둑과 무너진 탑이 한 덩이다. 발판을 가둔 우리만 쇠다.
    let court = Vec3::new(138.0, 0.0, 0.0);
    stone(out, CourtYard, court + Vec3::Y * PROUD, Quat::IDENTITY, Vec3::ONE);
    out.push(instance(CourtCage, court, Quat::IDENTITY, Vec3::ONE, Vec3::splat(1.6).extend(1.0), PLAIN));
    let ([west, east, _], count) = (VIADUCT, 4);
    let long = (east - west) / count as f32;
    for n in 0..count {
        let turn = Quat::from_rotation_y(if n % 2 == 0 { 0.0 } else { PI });
        stone(out, Viaduct, Vec3::new(west + (n as f32 + 0.5) * long, 0.0, 0.0), turn, Vec3::new(long / 10.5, 1.0, 1.0));
    }
    let (at, _) = lone_tower();
    stone(out, LoneTower, at - Vec3::Y * 25.0, Quat::from_rotation_y(FRAC_PI_2), Vec3::ONE);
}
