//! 모든 방에 도는 그림의 시험.

use super::*;
use sim::steeple::roads;

/// 걷는 데마다 발밑에 널이 있다. 짝이 놓는 널은 다 놓인 모습으로 잰다.
#[test]
fn every_road_is_drawn_underfoot() {
    let level = Level::of(Place::Steeple);
    let mut out = vec![];
    decor(&mut out, &level);
    // 굽이의 바깥으로 도는 상의 널은 가운데의 길이보다 길다.
    for lane in &level.floor.as_ref().unwrap().throne.lanes {
        lane.parts.iter().for_each(|&(_, at, turn)| slab(&mut out, at, turn, if at.x < SPANS[BOARD][1] { [2.5, sim::steeple::board::WIDE] } else { [2.3, 4.2] }));
    }
    // 건네주는 판이 오가는 골이다.
    use sim::steeple::board::{GULF, GULFS, WIDE, measure};
    let gulf = |p: Vec3| p.x < SPANS[BOARD][1] && (0..2).any(|n| { let (s, by) = measure(1 - n, p); by.abs() < WIDE / 2.0 && (GULFS[n] - 0.3..GULFS[n] + GULF + 0.3).contains(&s) });
    let floors: Vec<u32> = [&[SteBoard][..], board::FLOORS, stair::FLOORS, hush::FLOORS, wind::FLOORS, stage::FLOORS].concat().into_iter().map(|s| s as u32).collect();
    let mut missing = vec![];
    for room in BOARD..STAGE {
        let near: Vec<_> = out.iter().filter(|i| floors.contains(&i.shape) && (SPANS[room][0] - 3.0..SPANS[room][1] + 3.0).contains(&i.model.w_axis.x)).collect();
        for (p, _) in roads(room).iter().flat_map(|line| along(&line[0], 0.9)).filter(|(p, _)| !gulf(*p)) {
            // 널 사이의 틈으로 빠지지 않게 세 자리에서 잰다.
            let under = [Vec3::ZERO, Vec3::new(0.16, 0.0, 0.09), Vec3::new(-0.12, 0.0, 0.19)].into_iter().any(|off| near.iter().any(|i| {
                let at = i.model.inverse().transform_point3(p + off);
                at.x.abs() < PLANK[0] / 2.0 && at.z.abs() < PLANK[1] / 2.0 && at.y.abs() < 0.45
            }));
            if !under && ![board::bare, stair::bare, hush::bare, wind::bare][room](p) {
                missing.push((room, polar(room, p), p));
            }
        }
    }
    assert!(missing.is_empty(), "{} {:?}", missing.len(), &missing[..missing.len().min(12)]);
}

/// 걸린 등마다 벽이나 줄에 매였다: 나가는 문의 벽등은 문 곁 벽의 낯에 붙어 있다.
#[test]
fn the_amber_lamp_hangs_beside_every_way_out() {
    let mut out = vec![];
    decor(&mut out, &Level::of(Place::Steeple));
    for room in BOARD..STAGE {
        let (sill, inward) = amber(room).unwrap();
        let (foot, _) = frame(room, sill, inward);
        assert!(out.iter().any(|i| i.shape == SteSconce as u32 && (2.0..5.0).contains(&i.model.w_axis.truncate().distance(foot))), "{room}");
    }
}
