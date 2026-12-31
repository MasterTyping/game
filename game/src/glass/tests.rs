//! 모든 방에 도는 그림의 시험.

use super::*;
use sim::level::Level;
use sim::glass::{SPANS, polar, roads};

/// 걷는 데마다 발밑에 그림이 있다. 널과 돌바닥의 모형이 규칙의 자리를 덮는다.
#[test]
fn every_road_is_drawn_underfoot() {
    let level = Level::of(Place::Glass);
    let mut out = vec![];
    decor(&mut out);
    // 덮개는 떨어지기 전까지 바닥이다.
    puzzle::lid(&mut out, 0.0);
    let floors: Vec<u32> = [&[GlaPlank0, GlaPlank1, GlaCap][..], gallery::FLOORS, puzzle::FLOORS, flume::FLOORS, cascade::FLOORS, rose::FLOORS].concat().into_iter().map(|s| s as u32).collect();
    let models = crate::shapes::pack(crate::shapes::GLASS);
    let mut missing = vec![];
    for room in GALLERY..=ROSE {
        let near: Vec<_> = out.iter().filter(|i| floors.contains(&i.shape) && (SPANS[room][0]..SPANS[room][1]).contains(&i.model.w_axis.x)).collect();
        for back in [false, true] {
            let mut floor = level.floor.clone().unwrap();
            floor.visited[ROSE] = back;
            for (p, _) in roads(&floor, room).iter().flat_map(|line| along(&line[0], 0.9)) {
                // 널 사이의 틈으로 빠지지 않게 세 자리에서 잰다. 조각 방의 고리와 쪽은 원점이 방의 가운데에 있어 멀리까지 찾는다.
                let under = [Vec3::ZERO, Vec3::new(0.11, 0.0, 0.07), Vec3::new(-0.09, 0.0, 0.15)].into_iter().any(|off| near.iter().filter(|i| i.model.w_axis.truncate().distance(p) < 18.0).any(|i| {
                    let to = i.model.inverse();
                    let (from, way) = (to.transform_point3(p + off + Vec3::Y * 0.6), to.transform_vector3(Vec3::NEG_Y));
                    let range = models.ranges[crate::shapes::packed(i.shape).unwrap().1].clone();
                    models.vertices[range.start as usize..range.end as usize].chunks_exact(3).any(|tri| hit(from, way, [0, 1, 2].map(|k| tri[k].position)).is_some_and(|d| d < 1.2))
                }));
                let bare = [gallery::bare, puzzle::bare, flume::bare, cascade::bare, rose::bare][room];
                if !under && !bare(p) {
                    missing.push((room, polar(room, p), p));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{} {missing:?}", missing.len());
}

/// 그린 배는 사람을 태운 규칙의 배와 같은 자리에 있다. 매여 있을 때도, 물길을 가는 동안에도 그렇다.
#[test]
fn the_barge_is_drawn_under_its_rider() {
    let mut world = World::new(Level::of(Place::Glass));
    world.join(0);
    let hull = |w: &World| { let f = &w.level.floor.as_ref().unwrap().glass.flume; (f.gone, w.level.blocks[f.hull[0]].clone()) };
    let (start, deck) = hull(&world);
    let p = world.players[0].as_mut().unwrap();
    (p.pos, p.prev_pos) = (deck.center + Vec3::Y * 1.2, deck.center + Vec3::Y * 1.2);
    // 첫 물막이는 짝이 열어 둔 것으로 친다.
    world.level.switches.iter_mut().filter(|s| s.group == sim::glass::flume::WEDGES).for_each(|s| s.on_until = u32::MAX);
    world.level.floor.as_mut().unwrap().glass.flume.arms[0] = 1.0;
    for _ in 0..240 {
        let (_, deck) = hull(&world);
        let mut out = vec![];
        flume::scene(&mut out, &world, 0.0, 0.0);
        let drawn = out.iter().find(|i| i.shape == FluHull as u32).expect("배");
        let off = drawn.model.w_axis.truncate() - deck.center;
        assert!(off.with_y(0.0).length() < 0.05 && off.y.abs() < 0.4, "{off}");
        assert!(drawn.model.x_axis.truncate().dot(deck.rot * Vec3::X) > 0.999);
        world.step([sim::Input::default(); 2]);
    }
    assert!(hull(&world).0 > start + 10.0, "배가 떠나지 않았다");
}

/// 무대는 옛 온실의 빛과 그림 그대로다.
#[test]
fn the_stage_looks_as_it_did() {
    let (old, new) = (Level::of(Place::Crystal), Level::of(Place::Glass));
    let last = old.floor.as_ref().unwrap().visited.len() - 1;
    let of = |level: &Level, room: usize| {
        let mood = crate::hall::mood(level, Some(room));
        (format!("{:?}", (mood.low, mood.high, mood.key, mood.mist, mood.density, mood.sun, mood.shut, mood.far)), format!("{:?}", (mood.spring, mood.pit, mood.wet, mood.flicker, mood.window, mood.ends, mood.kind)), mood.weather.is_none(), crate::models::sky(level, Some(room), false) == crate::render::Sky::Evening)
    };
    assert_eq!(of(&old, last), of(&new, STAGE));
    let list = |level: &Level, room: usize| {
        let mut all: Vec<String> = crate::models::scenery(level, Some(room)).iter().map(|i| format!("{} {:?} {:?} {} {}", i.shape, i.model, i.color, i.material, i.form)).collect();
        all.sort();
        all
    };
    let (old, new) = (list(&old, last), list(&new, STAGE));
    let odd: Vec<_> = old.iter().filter(|i| !new.contains(i)).chain(new.iter().filter(|i| !old.contains(i))).take(12).collect();
    assert!(odd.is_empty() && old.len() == new.len(), "{} {} {odd:#?}", old.len(), new.len());
}

fn hit(from: Vec3, way: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (u, v) = (b - a, c - a);
    let n = way.cross(v);
    let det = u.dot(n);
    if det.abs() < 1e-9 {
        return None;
    }
    let s = from - a;
    let q = s.cross(u);
    let (x, y, d) = (s.dot(n) / det, way.dot(q) / det, v.dot(q) / det);
    (x >= 0.0 && y >= 0.0 && x + y <= 1.0 && d >= 0.0).then_some(d)
}
