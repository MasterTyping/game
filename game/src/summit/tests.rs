use sim::World;
use sim::level::Level;
use sim::summit::{crane, ramp, stair};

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
