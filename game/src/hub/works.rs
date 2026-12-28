//! 안뜰에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::{Quat, Vec3};
use sim::World;
use sim::hub::works::LANDING;
use sim::hub::{FLOORS, chair};

use crate::devices::{kindled, motes};
use crate::forms::tinted;
use crate::fx;
use crate::models::{hex, instance};
use crate::render::{AURA, GLOW, Instance, PLAIN, STONE};
use crate::shapes::Shape;
use crate::sound::{BELL, CHOIR, HARP, Note, TAIKO, WOOD};
use crate::works::Works;

pub const WORKS: Works = Works {
    kits: &[(
        include_bytes!("../../assets/dressing/hub.glb"),
        &[
            (Shape::StairWest, "StairWest"),
            (Shape::StairEast, "StairEast"),
            (Shape::StairClock, "StairClock"),
            (Shape::StairCrystal, "StairCrystal"),
            (Shape::StairHighWest, "StairHighWest"),
            (Shape::StairHighEast, "StairHighEast"),
            (Shape::StairPeak, "StairPeak"),
            (Shape::Bastion, "Bastion"),
            (Shape::Bartizan, "Bartizan"),
            (Shape::BartizanFoot, "BartizanFoot"),
            (Shape::BartizanRoof, "BartizanRoof"),
            (Shape::Tribune, "Tribune"),
            (Shape::ChairGarden, "ChairGarden"),
            (Shape::ChairClock, "ChairClock"),
            (Shape::ChairCrystal, "ChairCrystal"),
            (Shape::ChairHeart, "ChairHeart"),
            (Shape::ChairThrone, "ChairThrone"),
            (Shape::ChairPlace, "ChairPlace"),
        ],
    )],
    standing: &[],
    plain: &[Shape::Bartizan, Shape::ChairPlace],
    jutting: &[],
    scene,
    cue,
    // 의자가 내려오는 화음과, 나무 다리가 돌에 닿는 소리.
    sounds: &[(0.5, &[
        Note::new(&HARP, 0.0, 0.5, 392.0, 392.0, 0.5),
        Note::new(&HARP, 0.18, 0.5, 494.0, 494.0, 0.5),
        Note::new(&CHOIR, 0.3, 1.2, 294.0, 294.0, 0.5),
    ]), (0.6, &[
        Note::new(&TAIKO, 0.0, 0.14, 82.0, 50.0, 1.0),
        Note::new(&WOOD, 0.0, 0.06, 240.0, 150.0, 0.8),
        Note::new(&BELL, 0.04, 0.9, 587.0, 587.0, 0.6),
    ])],
};

const CHAIRS: [Shape; 5] = [Shape::ChairGarden, Shape::ChairClock, Shape::ChairCrystal, Shape::ChairHeart, Shape::ChairThrone];
/// 층마다의 빛. 빈자리의 넋과 의자가 내려앉을 때의 빛이 띤다.
const LIGHT: [u32; 5] = [0x74c06a, 0xe0b440, 0x6cb4d0, 0xd0584a, 0xa884d8];

/// 샘가에 둘러앉은 다섯 자리. 아직 이기지 못한 층의 자리는 비었고, 그 층의 빛깔로 의자의 넋이 숨 쉰다.
fn scene(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    // 성벽의 수정 벽감도 온실의 얼음처럼 고드름과 수정을 두른다.
    crate::crystal::curtain_ice(out, world, [f32::MIN, f32::MAX], |foot| foot);
    let landing = world.level.floor.as_ref().and_then(|f| f.hub.landing);
    let done = |n: usize| world.party.cleared.contains(&FLOORS[n]);
    for n in 0..FLOORS.len() {
        let (at, mut turn) = chair(n);
        out.push(instance(Shape::ChairPlace, at, turn, Vec3::ONE, Vec3::splat(1.1).extend(1.0), STONE));
        let own = kindled(hex(LIGHT[n]));
        if !done(n) {
            // 아직 돌아오지 않은 의자는 제 층의 빛깔로 어른거리는 넋이다.
            let breath = 0.75 + 0.25 * (time * 1.3 + n as f32 * 1.1).sin();
            let (at, size) = (at + Vec3::Y * 0.11, Vec3::splat(1.08));
            out.push(instance(CHAIRS[n], at, turn, size, (own * 1.3).extend(0.62 * breath), GLOW));
            fx::light(out, CHAIRS[n], at, turn, size, (own, 1.1 * breath), (AURA, tinted(0, 40, (time * 0.03 + n as f32 * 0.2).fract())));
            fx::floor(out, at + Vec3::Y * 0.02, 3.6, (own, 0.55 * breath), (3, 0.0));
            motes(out, at, 1.0, own, time, n as u32 + 70, 3);
            continue;
        }
        fx::floor(out, at + Vec3::Y * 0.07, 3.0, (own, 0.35), (3, 0.0));
        // 다 돌아온 뒤에는 모두 꼭대기의 옥좌 문을 바라본다.
        if done(4) {
            let door = Vec3::new(62.4, 0.0, -24.0) - at;
            turn = Quat::from_rotation_y(door.x.atan2(door.z));
        }
        let age = landing.filter(|l| l.0 == n).map_or(1.0, |l| ((world.tick - l.1) as f32 + t) / LANDING as f32).min(1.0);
        // 위에서 천천히 내려와 마지막에 툭 앉는다.
        let fall = (1.0 - age * age) * 3.0;
        let spin = Quat::from_rotation_y((1.0 - age) * 1.4);
        out.push(instance(CHAIRS[n], at + Vec3::Y * (0.11 + fall), turn * spin, Vec3::splat(1.08), Vec3::splat(1.5).extend(1.0), PLAIN));
    }
}

fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let color = (0..5).min_by(|&a, &b| chair(a).0.distance(at).total_cmp(&chair(b).0.distance(at))).map_or(0xffffff, |n| LIGHT[n]);
    let run = |long: f32| Some(age / long).filter(|p| *p < 1.0);
    match n {
        0 => fx::rising(out, at, color, run(60.0), (14, 1.2), seed),
        // 툭 앉으며 돌바닥의 먼지를 일으킨다.
        1 => {
            fx::ring(out, at + Vec3::Y * 0.12, 4.2, color, run(26.0));
            fx::burst(out, at, 3.2, 0x9a9084, (seed, age / 46.0));
            fx::rubble(out, at, age, (8, 0.14), 0x9a9084, seed);
        }
        _ => {}
    }
}
