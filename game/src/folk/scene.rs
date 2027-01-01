//! 확인용 그림. 남탑 꼭대기에서 두 사람이 할 일을 그 층의 화면과 같은 눈에서 찍는다.
//!
//! `--critters=Duo --shot=40,90`: 장면마다 그 틱의 그림을 `shot-<장면>-<틱>.png`로 남긴다. `--critters=Duo:cover`는 그 장면만이고, `cover0+rope`처럼 이어 적는다.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3, Vec4};
use sim::camera::Pose;
use sim::castle::Place;
use sim::folk::{Pose as Act, Stand, Who};
use sim::level::Level;
use sim::{RADIUS, World};

use super::Folk;
use super::duo::{self, BESIDE, Deed, Duo, ROPE, WINCH};
use crate::anim::{Animator, Cast, Skeleton};
use crate::devices::cord;
use crate::lantern::{Lantern, carrier, lights, wearer};
use crate::models::{actors, hex, instance, posture};
use crate::render::{Frame, GLOW, Instance, PLAIN, Renderer, SKY};
use crate::settings::Graphics;
use crate::shapes::{self, LAMPS, Shape};

/// 다른 것이 비치지 않는 하늘 높이 떠 있는 널마루.
const FLOOR: Vec3 = Vec3::new(0.0, 400.0, 0.0);
/// 사람의 키와 그 눈의 자리는 `target/work/f6/layout.py`의 것이다.
fn spot(r: f32, a: f32, y: f32) -> Vec3 {
    FLOOR + Vec3::new(r * a.to_radians().cos(), y, -r * a.to_radians().sin())
}
const LINES: [f32; 2] = [230.0, 274.0];

struct Scene {
    name: &'static str,
    /// 눈, 보는 점, 렌즈.
    view: fn() -> (Vec3, Vec3, f32),
    /// 두 사람의 발자리와 보는 쪽.
    stand: fn(f32) -> [(Vec3, Vec3); 2],
    deeds: fn(f32, [Vec3; 2]) -> [Option<Deed>; 2],
    /// 두 덮개를 씌운 몫.
    covers: fn(f32) -> [f32; 2],
    stiff: bool,
}

/// 묻고 덮고 떼는 화면.
fn asking() -> (Vec3, Vec3, f32) {
    (spot(8.6, 252.0, 2.5), spot(1.0, 252.0, 1.0), 36.0)
}
/// 그 화면과 같은 쪽에서 가까이.
fn near() -> (Vec3, Vec3, f32) {
    (spot(5.8, 253.0, 1.7), spot(3.0, 253.0, 0.85), 40.0)
}
/// 두 사람이 저마다 제 줄 앞에 선다.
fn lines(_: f32) -> [(Vec3, Vec3); 2] {
    LINES.map(|a| (spot(2.6 + ROPE, a, 0.0), (spot(0.0, 0.0, 0.0) - spot(2.6 + ROPE, a, 0.0)).normalize()))
}
/// `n`이 짝의 곁에 가서 그 허리의 등을 본다.
fn beside(n: usize) -> [(Vec3, Vec3); 2] {
    let mut both = lines(0.0);
    let (mate, way) = both[1 - n];
    let [right, back] = BESIDE[n];
    let at = mate + way.cross(Vec3::Y) * right - way * back;
    let lamp = mate + way.cross(Vec3::Y) * [0.17, -0.05][n] - way * [0.18, 0.21][n];
    both[n] = (at, (lamp - at).normalize());
    both
}

fn nothing(_: f32, _: [Vec3; 2]) -> [Option<Deed>; 2] {
    [None; 2]
}

const SCENES: [Scene; 11] = [
    Scene { name: "bare", view: asking, stand: lines, deeds: nothing, covers: |_| [0.0; 2], stiff: false },
    Scene { name: "one", view: asking, stand: lines, deeds: nothing, covers: |_| [1.0, 0.0], stiff: false },
    Scene { name: "both", view: asking, stand: lines, deeds: nothing, covers: |_| [1.0; 2], stiff: false },
    Scene { name: "cover0", view: asking, stand: |_| beside(0), deeds: |t, rims| [(50.0..75.0).contains(&t).then_some(Deed::Cover(rims[0])), None], covers: |t| [((t - 50.0) / 24.0).clamp(0.0, 1.0), 0.0], stiff: false },
    Scene { name: "cover1", view: near, stand: |_| beside(1), deeds: |t, rims| [None, (50.0..75.0).contains(&t).then_some(Deed::Cover(rims[1]))], covers: |t| [0.0, ((t - 50.0) / 24.0).clamp(0.0, 1.0)], stiff: false },
    Scene { name: "rope", view: || (spot(1.9, 325.0, 1.35), spot(2.8, 255.0, 0.95), 44.0), stand: lines, deeds: |t, _| LINES.map(|a| (t < 120.0).then_some(Deed::Rope(spot(2.6, a, 0.0)))), covers: |_| [1.0; 2], stiff: false },
    Scene { name: "hold", view: asking, stand: lines, deeds: |t, _| LINES.map(|a| (t < 120.0).then_some(Deed::Rope(spot(2.6, a, 0.0)))), covers: |_| [1.0; 2], stiff: false },
    Scene {
        name: "crank",
        view: || (spot(2.6, 322.0, 1.5), FLOOR + Vec3::new(0.0, 0.85, 0.2), 40.0),
        stand: |_| [(FLOOR + Vec3::Z * WINCH, Vec3::NEG_Z), (FLOOR + Vec3::new(5.0, 0.0, 0.0), Vec3::NEG_Z)],
        deeds: |t, _| [Some(Deed::Crank(handle(t))), None],
        covers: |_| [0.0; 2],
        stiff: false,
    },
    Scene { name: "bind", view: || (spot(1.9, 340.0, 1.65), FLOOR + Vec3::new(-0.1, 1.2, -0.1), 44.0), stand: |_| [(FLOOR + Vec3::new(0.0, 0.0, 0.32), Vec3::NEG_Z), (FLOOR + Vec3::new(-1.5, 0.0, 1.1), Vec3::new(0.6, 0.0, -0.8))], deeds: |t, _| [(30.0..110.0).contains(&t).then_some(Deed::Lend(LENT)), None], covers: |_| [1.0; 2], stiff: true },
    Scene { name: "bow", view: || (spot(4.0, 285.0, 1.5), spot(0.0, 0.0, 0.85), 34.0), stand: |_| [(FLOOR - Vec3::X * 0.55, Vec3::Z), (FLOOR + Vec3::X * 0.55, Vec3::Z)], deeds: |t, _| [None, (40.0..80.0).contains(&t).then_some(Deed::Bow)], covers: |_| [1.0; 2], stiff: true },
    Scene { name: "walk", view: || (spot(3.6, 285.0, 1.4), spot(0.0, 0.0, 0.85), 34.0), stand: |t| [-0.6, 0.6].map(|x| (FLOOR + Vec3::new(x, 0.0, t * 4.4 / 60.0 - 5.0), Vec3::Z)), deeds: nothing, covers: |_| [1.0; 2], stiff: true },
];

/// 볕뉘에게 맡긴 손목이 놓이는 자리와, 볕뉘의 발자리.
const LENT: Vec3 = Vec3::new(FLOOR.x - 0.12, FLOOR.y + 1.13, -0.07);
const KNELT: Vec3 = Vec3::new(FLOOR.x - 0.12, FLOOR.y, -0.95);

/// 시험 물레의 굴대와, 그 손잡이의 가운데.
const AXLE: Vec3 = Vec3::new(0.0, 0.9, 0.0);
fn handle(t: f32) -> Vec3 {
    let a = -t * 0.06;
    FLOOR + AXLE + Vec3::new(0.0, a.cos(), a.sin()) * 0.16
}

pub fn shoot(only: &str, ticks: &str) {
    let mut renderer = Renderer::new(None, 1920, 1080, &crate::hud::pictures(), Graphics::default());
    renderer.fetch(std::array::from_fn(|n| n == LAMPS || n == Who::Byeotnwi as usize), true);
    let casts = [(shapes::ONE, shapes::CAT), (shapes::TWO, shapes::BIRD)].map(|(kid, beast)| Cast::new([kid, beast].map(Skeleton::load)));
    for scene in SCENES.iter().filter(|s| only.is_empty() || only.split('+').any(|n| n == s.name)) {
        for late in ticks.split(',').map(|t| t.parse::<u32>().expect("--shot에는 틱 번호를 적어 주세요")) {
            renderer.capture(&frame(scene, &casts, late)).save(format!("shot-{}-{late}.png", scene.name)).expect("그림을 저장할 수 없습니다");
        }
    }
}

/// 놀이에서와 똑같이 틱마다 움직여 그 순간까지 간다. 틱마다 `seen`에 보인다.
fn play(scene: &Scene, casts: &[Cast; 2], late: u32, mut seen: impl FnMut(u32, &World, &[Animator; 2])) -> (World, [Animator; 2], [Lantern; 2]) {
    let mut world = World::new(Level::of(Place::Steeple));
    (0..2).for_each(|i| world.join(i));
    world.story = false;
    // 지하실을 지나 등을 바꿔 찬 뒤다.
    sim::well::win(&mut world, sim::well::LEAVES.len() - 1);
    let mut animators: [Animator; 2] = std::array::from_fn(|i| Animator::new(&casts[i]));
    let (mut duos, mut lanterns): ([Duo; 2], [Lantern; 2]) = Default::default();
    for tick in 0..=late {
        let t = tick as f32;
        let (now, old) = ((scene.stand)(t), (scene.stand)((t - 1.0).max(0.0)));
        let deeds = (scene.deeds)(t, [lanterns[0].rim(), lanterns[1].rim()]);
        for i in 0..2 {
            let p = world.players[i].as_mut().unwrap();
            let [at, was] = [now[i].0, old[i].0].map(|f| f + Vec3::Y * RADIUS);
            (p.pos, p.prev_pos, p.vel, p.facing, p.ground) = (at, was, (at - was) * 60.0, now[i].1, Some(Vec3::Y));
            (animators[i].human, animators[i].slung) = (true, true);
            duos[i].tick(&mut animators[i], p, deeds[i], scene.stiff && i == 0);
            animators[i].tick(&casts[i], p, false, false);
        }
        for (k, lantern) in lanterns.iter_mut().enumerate() {
            lantern.cover = Some((scene.covers)(t)[k]);
            let mut hang = |i: usize, sling: bool| {
                let look = animators[i].look(&casts[i], 1.0);
                let model = posture(&world, (i, world.players[i].as_ref().unwrap()), 1.0, &look);
                if sling { lantern.sling((i, k), &casts[i].kid, model, &look) } else { lantern.tick((i, k), &casts[i].kid, model, &look) }
            };
            hang(wearer(&world, k).unwrap(), false);
            hang(carrier(&world, k).unwrap(), true);
        }
        seen(tick, &world, &animators);
    }
    (world, animators, lanterns)
}

fn frame(scene: &Scene, casts: &[Cast; 2], late: u32) -> Frame {
    let (mut world, animators, lanterns) = play(scene, casts, late, |_, _, _| ());
    world.level.enemies.clear();
    let mut folk = Folk { ready: std::array::from_fn(|n| n == Who::Byeotnwi as usize), ..Default::default() };
    if scene.name == "bind" {
        world.folk = vec![Stand { who: Who::Byeotnwi, feet: KNELT, facing: Vec3::Z, pose: Act::Bind, since: 0 }];
        (0..late.max(60)).for_each(|_| folk.tick(&world));
        folk.ready[Who::Byeotnwi as usize] = true;
    }
    let (mut instances, mut bones) = actors(&world, 1.0, casts, &animators, &Default::default(), (&crate::puppet::Troupe::load(), &Default::default()), (&crate::critters::Critters::load(), &folk, &Default::default(), &lanterns), (&[], 0.0));
    instances.retain(|i| i.material != GLOW || i.model.w_axis.y > 300.0);
    instances.push(instance(Shape::Ball, FLOOR, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::ONE, SKY));
    for x in -3..=3 {
        for z in -3..=3 {
            let turn = Quat::from_rotation_y(if (x + z) % 2 == 0 { 0.0 } else { PI });
            instances.push(instance(Shape::VilDeck, FLOOR + Vec3::new(x as f32 * 3.0, 0.0, z as f32 * 2.7), turn, Vec3::ONE, Vec4::ONE, PLAIN));
        }
    }
    if matches!(scene.name, "bare" | "one" | "both" | "rope" | "hold") {
        LINES.iter().for_each(|a| cord(&mut instances, Shape::CordRope, spot(2.6, *a, 0.55), spot(2.6, *a, 5.0), 0.42));
    }
    if let Some(hands) = ["R", "L"].map(|side| folk.pinch(Who::Byeotnwi, side, 1.0)).into_iter().collect::<Option<Vec<_>>>() {
        let look = animators[0].look(&casts[0], 1.0);
        let model = posture(&world, (0, world.players[0].as_ref().unwrap()), 1.0, &look);
        duo::splint(&mut instances, &mut bones, &casts[0].kid, &look, model);
        let wrist = (model * casts[0].kid.wrist(&look.bones, "L")).w_axis.truncate();
        duo::linen(&mut instances, hands[0], wrist);
    }
    if scene.name == "crank" {
        // 물레가 놓일 자리의 어림. 굴대와 팔과 손잡이뿐이다.
        let (axle, grip) = (FLOOR + AXLE, handle(late as f32));
        let mut rod = |from: Vec3, to: Vec3, thick: f32, color: u32| instances.push(instance(Shape::Cylinder, from.midpoint(to), Quat::from_rotation_arc(Vec3::Y, (to - from).normalize()), Vec3::new(thick, from.distance(to), thick), hex(color).extend(1.0), PLAIN));
        rod(axle - Vec3::X * 0.5, axle + Vec3::X * 0.24, 0.09, 0x3a3028);
        rod(axle + Vec3::X * 0.22, grip + Vec3::X * 0.22, 0.05, 0x2a2826);
        rod(grip - Vec3::X * 0.24, grip + Vec3::X * 0.24, 0.045, 0x5a4028);
        rod(axle.with_y(FLOOR.y) - Vec3::X * 0.42, axle - Vec3::X * 0.42, 0.14, 0x3a3028);
    }
    instances.sort_by_key(Instance::order);
    let (eye, target, lens) = (scene.view)();
    Frame { views: vec![(Pose { lens, ..Pose::new(eye, target) }, (Vec2::ZERO, Vec2::new(1920.0, 1080.0)))], heroes: [FLOOR.extend(-1.0); 3], instances, bones, ui: vec![], veil: None, under: 0, time: late as f32 / 60.0 % TAU, sky: crate::render::Sky::Evening, mood: crate::hall::Mood::OPEN, lamps: lights(&lanterns, 1.0, (scene.covers)(late as f32).map(|c| 1.0 - 0.75 * c)).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 장면을 돌리며 틱마다 `i`번째 사람의 두 손목과, 몸짓이 준 자리와 몫을 본다.
    fn hands(name: &str, i: usize, late: u32, mut look: impl FnMut(u32, [Vec3; 2], [(Vec3, f32); 2])) {
        let casts = [(shapes::ONE, shapes::CAT), (shapes::TWO, shapes::BIRD)].map(|(kid, beast)| Cast::new([kid, beast].map(Skeleton::load)));
        play(SCENES.iter().find(|s| s.name == name).unwrap(), &casts, late, |tick, world, animators| {
            let (p, pose) = (world.players[i].as_ref().unwrap(), animators[i].look(&casts[i], 1.0));
            let model = posture(world, (i, p), 1.0, &pose);
            look(tick, ["R", "L"].map(|side| (model * casts[i].kid.wrist(&pose.bones, side)).w_axis.truncate()), animators[i].give);
        });
    }

    /// 단추를 누른 틱부터 24틱 동안, 덮개가 걸이를 떠난 뒤로는 두 손이 늘 그것을 쥐고 있다.
    #[test]
    fn hands_never_leave_the_cover() {
        let mut wrong = vec![];
        for (i, name) in ["cover0", "cover1"].into_iter().enumerate() {
            hands(name, i, 74, |tick, wrists, give| {
                for n in (0..2).filter(|_| tick >= 56) {
                    let off = wrists[n].distance(give[n].0);
                    if off > 0.03 {
                        wrong.push(format!("{}P {tick}틱 손 {n}: {off:.3} {}", i + 1, give[n].0 - FLOOR));
                    }
                }
            });
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// 굳은 손은 맡길 때도 거둘 때도 튀지 않는다.
    #[test]
    fn the_stiff_hand_is_lent_without_a_jerk() {
        let (mut last, mut most) = (None, 0.0_f32);
        hands("bind", 0, 140, |tick, wrists, _| {
            most = most.max(last.replace(wrists[1]).filter(|_| tick > 1).map_or(0.0, |l: Vec3| l.distance(wrists[1])));
        });
        assert!(most < 0.06, "한 틱에 {most}");
    }
}
