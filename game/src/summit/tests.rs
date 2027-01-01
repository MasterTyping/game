use sim::World;
use sim::level::Level;
use sim::summit::{AXIS, RISE, crane, ramp, stair};

use super::*;

/// 사람이 딛는 길마다 발밑에 그려진 널이나 돌이 있다.
#[test]
fn every_road_is_drawn_underfoot() {
    let level = Level::of(Place::Summit);
    let mut out = vec![];
    decor(&mut out, &level);
    // 이 층의 것과, 빌려 쓰는 첨탑의 널.
    use crate::shapes::{STEEPLE, SUMMIT, pack, packed};
    let models = [(SUMMIT, pack(SUMMIT)), (STEEPLE, pack(STEEPLE))];
    // 디딘 면의 세모를 위에서 본 그림에 담는다.
    let mut floors = vec![];
    for i in &out {
        let Some((models, n)) = packed(i.shape).and_then(|(p, n)| Some((&models.iter().find(|m| m.0 == p)?.1, n))) else { continue };
        for tri in models.vertices[models.ranges[n].start as usize..models.ranges[n].end as usize].chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| i.model.transform_point3(Vec3::from(tri[k].position)));
            let up = (b - a).cross(c - a);
            if up.y > up.length() * 0.7 {
                floors.push([a, b, c]);
            }
        }
    }
    let under = |p: Vec3| floors.iter().any(|[a, b, c]| {
        let side = |a: Vec3, b: Vec3| (b.x - a.x) * (p.z - a.z) - (b.z - a.z) * (p.x - a.x);
        let s = [side(*a, *b), side(*b, *c), side(*c, *a)];
        (s.iter().all(|s| *s >= 0.0) || s.iter().all(|s| *s <= 0.0)) && ((a.y + b.y + c.y) / 3.0 - p.y).abs() < 0.35
    });
    let roads = [&ramp::helix()[..], &crane::LINES[0][0], &crane::LINES[1][0], &crane::CLOSE[0][0], &crane::CLOSE[1][0], &crane::HOME[0][0], &crane::HOME[1][0], &stair::ROAD];
    for (n, road) in roads.into_iter().enumerate() {
        for p in road.iter().step_by(3) {
            // 널의 틈에 떨어진 점을 곁에서 한 번 더 본다.
            let all = [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].iter().filter(|o| under(*p + **o * 0.08)).count();
            assert!(all >= 3, "{n} {p} {all}");
        }
    }
}

/// 꼭대기의 등은 마감돌이 놓인 뒤 모두 꺼지고, 남은 것은 아침뿐이다.
#[test]
fn every_lamp_goes_out() {
    let mut w = World::new(Level::of(Place::Summit));
    sim::summit::climb(&mut w);
    w.join(0);
    w.step([sim::Input::IDLE; 2]);
    let lamps = |w: &World| {
        let (mut mood, mut glows) = (crate::hall::mood(&w.level, Some(CRANE)).at(0.0, true, false), vec![]);
        super::mood(w, 1.0, &mut mood, &mut glows);
        glows.len()
    };
    assert!(lamps(&w) > 6);
    w.level.floor.as_mut().unwrap().summit.hoist.set = hoist::DARK + 200;
    assert_eq!(lamps(&w), 0);
}

/// 마을의 불빛은 마루의 등이 꺼진 다음에야 하나씩 꺼져, 비추는 화면이 그치기 전에 다 꺼진다.
#[test]
fn the_village_goes_dark_last() {
    let mut w = World::new(Level::of(Place::Summit));
    sim::summit::climb(&mut w);
    w.join(0);
    let mut count = |set: u32| {
        w.level.floor.as_mut().unwrap().summit.hoist.set = set;
        let mut out = vec![];
        super::windows(&mut out, &w);
        // 연기는 남는다.
        out.iter().filter(|i| i.color.z < i.color.x * 0.5).count()
    };
    let all = count(0);
    assert!(all > 60 && count(vale::LIGHTS_OUT) == all && count(hoist::FAR + hoist::DIM - 20) == 0, "{all}");
}

/// 이름이 오르는 내내 빈 밧줄의 끝이 보이고, 떠오른 화면에는 밧줄이 크게 걸리고 그 너머의 마을이 마루에 가리지 않는다.
#[test]
fn the_end_shows_the_crane() {
    use glam::Vec2;
    let screen = (Vec2::ZERO, Vec2::new(1280.0, 720.0));
    let seen = |pose: Pose, p: Vec3| crate::ui::project(pose, screen, p).filter(|p| (0.0..1280.0).contains(&p.x) && (0.0..720.0).contains(&p.y));
    for second in 0..30 {
        for calm in [false, true] {
            let end = seen(ending(second as f32, calm), spot(CRANE, 0.0, 0.0, DECK + 1.5));
            assert!(end.is_some_and(|p| p.x < 760.0), "{second} {end:?}");
        }
    }
    let over = ending(20.0, false);
    let [top, end] = [7.6, 0.6].map(|y| seen(over, spot(CRANE, 0.0, 0.0, DECK + y)).expect("밧줄이 다 보인다"));
    assert!(end.y - top.y > 250.0 && over.eye.distance(spot(CRANE, 0.0, 0.0, DECK + 4.0)) < 14.0, "{top} {end}");
    let village = AXIS[CRANE] + Vec3::new(-170.0, -RISE, -27.0);
    let edge = over.eye.lerp(village, (over.eye.y - DECK) / (over.eye.y - village.y));
    assert!(seen(over, village).is_some() && sim::summit::polar(CRANE, edge)[0] > 13.0, "{edge}");
}
