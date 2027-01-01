//! 모든 방에 도는 그림의 시험.

use super::*;
use sim::keep::{SPANS, polar, roads};

/// 걷는 데마다 발밑에 그림이 있다. 돌판과 널의 모형이 규칙의 자리를 덮는다.
#[test]
fn every_road_is_drawn_underfoot() {
    let level = Level::of(Place::Keep);
    let mut out = vec![];
    decor(&mut out, &level);
    let mut world = World::new(level);
    world.join(0);
    foot::scene(&mut out, &world, 0.0, 0.0);
    let floors: Vec<u32> = [&[KeeFlag0, KeeFlag1, KeeFlag2, GlaPlank0, GlaPlank1][..], court::FLOORS, attic::FLOORS, ring::FLOORS, model::FLOORS, cellar::FLOORS, foot::FLOORS].concat().into_iter().map(|s| s as u32).collect();
    let mut missing = vec![];
    for room in COURT..=FOOT {
        let near: Vec<_> = out.iter().filter(|i| floors.contains(&i.shape) && (SPANS[room][0]..SPANS[room][1]).contains(&i.model.w_axis.x)).collect();
        for back in [false, true] {
            let mut floor = world.level.floor.clone().unwrap();
            floor.visited[CELLAR] = back;
            for (p, _) in roads(&floor, room).iter().flat_map(|line| along(&line[0], 0.9)) {
                // 판 사이의 틈으로 빠지지 않게 세 자리에서 잰다.
                let under = [Vec3::ZERO, Vec3::new(0.16, 0.0, 0.09), Vec3::new(-0.12, 0.0, 0.19)].into_iter().any(|off| near.iter().any(|i| {
                    let at = i.model.inverse().transform_point3(p + off);
                    // 두 벌 다 원점이 윗면의 가운데다.
                    let half = if i.shape == GlaPlank0 as u32 || i.shape == GlaPlank1 as u32 { [0.5, 0.23] } else { [0.75, 0.5] };
                    at.x.abs() < half[0] && at.z.abs() < half[1] && at.y.abs() < 0.45
                }));
                let bare = [court::bare, attic::bare, ring::bare, model::bare, cellar::bare, foot::bare][room];
                if !under && !bare(p) {
                    missing.push((room, polar(room, p), p));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{} {:?}", missing.len(), &missing[..missing.len().min(12)]);
}

/// 갱의 맨 밑에 켜진 등은 마당의 첫 화면에서 가리는 벽 없이 보이는 자리에 있다. 세 방이 같은 자리에 그린다.
#[test]
fn the_same_lamp_burns_at_the_bottom_of_three_rooms() {
    let lamp = |room: usize| {
        let mut out = vec![];
        surround(&mut out, room);
        out.iter().filter(|i| i.shape == KeeAmberGlass as u32).map(|i| i.model.transform_point3(AMBER) - AXIS[room]).collect::<Vec<_>>()
    };
    for room in [COURT, RING, FOOT] {
        let at = lamp(room);
        assert!(at.len() == 1 && at[0].distance(BOTTOM) < 0.05, "{room} {at:?}");
    }
}

/// 비는 하늘이 트인 마당에만 온다.
#[test]
fn it_rains_only_in_the_court() {
    let mut world = World::new(Level::of(Place::Keep));
    world.join(0);
    world.step([sim::Input::IDLE; 2]);
    assert!(world.room() == Some(COURT) && !dry(&world));
}

/// 침상과 눈금과 들창은 지하실에만 있다. 앞의 네 방에서는 그림으로도 들키지 않는다.
#[test]
fn the_cellar_is_not_given_away() {
    let mut out = vec![];
    decor(&mut out, &Level::of(Place::Keep));
    let secret: Vec<u32> = cellar::PARTS.iter().map(|p| p.0 as u32).collect();
    let shown: Vec<_> = out.iter().filter(|i| secret.contains(&i.shape)).map(|i| i.model.w_axis.x).collect();
    assert!(shown.len() > 10 && shown.iter().all(|x| (SPANS[CELLAR][0]..SPANS[CELLAR][1]).contains(x)), "{shown:?}");
}
