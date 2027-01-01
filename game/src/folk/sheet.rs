//! 확인용 그림. 새 층의 날씨 아래 평평한 바닥에 한 사람씩 세워 찍고 한 장에 늘어놓는다.
//!
//! `--critters=Seogi:Sip`: 그 자세만 여덟 쪽에서.
//! `--critters=Folk`: 네 사람을 줄마다, 앞, 옆, 뒤, 얼굴과 자세들을 칸마다. `--critters=Seogi`: 한 사람을 크게. `--shot=60,90`처럼 적으면 그 틱만큼 선 뒤의 그림을 한 장씩 남긴다.

use glam::{Quat, Vec2, Vec3, Vec4};
use image::{RgbaImage, imageops};
use sim::camera::Pose;
use sim::castle::Place;
use sim::folk::{Pose as Act, Stand, Who};
use sim::level::Level;

use super::{Actor, CAST, kit};
use crate::models::{hex, instance, sky};
use crate::puppet::Stage;
use crate::render::{Frame, Instance, PLAIN, Renderer, SKY, SOFT};
use crate::settings::Graphics;
use crate::shapes::Shape;

/// 한 칸에 찍을 것. 자세, 카메라가 앞에서 옆으로 돈 각도(도), 얼굴을 가까이 보는지, 더 기다리는 틱.
type Shot = (Act, f32, bool, u32);

/// `what`이 이 그림의 이름이면 찍는다.
pub fn shoot(what: &str, ticks: &str) -> bool {
    if let Some(only) = what.strip_prefix("Duo") {
        super::scene::shoot(only.trim_start_matches(':'), ticks);
        return true;
    }
    let (what, pose) = what.split_once(':').unwrap_or((what, ""));
    let cast: Vec<Who> = CAST.iter().map(|k| k.who).filter(|who| what == "Folk" || format!("{who:?}") == what).collect();
    if cast.is_empty() {
        return false;
    }
    let (cell, across) = if cast.len() > 1 { (320, 12) } else { (640, 4) };
    let asked = [Act::Look, Act::Kneel, Act::Measure, Act::Stamp, Act::Pull, Act::Sit, Act::Ladle, Act::Cup, Act::Sip, Act::Bind].into_iter().find(|a| format!("{a:?}") == pose);
    let round = |act: Act| [0.0, 45.0, 90.0, 180.0, -90.0, -45.0].map(|turn| (act, turn, false, 0)).into_iter().chain([(act, 0.0, true, 0), (act, 50.0, true, 0)]).collect();
    let shots: Vec<Shot> = asked.map(round).unwrap_or(vec![
        (Act::Rest, 0.0, false, 0),
        (Act::Rest, 90.0, false, 0),
        (Act::Rest, 180.0, false, 0),
        (Act::Rest, 0.0, true, 0),
        (Act::Look, 0.0, true, 0),
        (Act::Talk, 25.0, true, 0),
        (Act::Walk, 70.0, false, 0),
        (Act::Walk, 70.0, false, 12),
        (Act::Write, 25.0, false, 0),
        (Act::Offer, 25.0, false, 0),
        (Act::Bow, 60.0, false, 0),
        (Act::Kneel, 25.0, false, 0),
    ]);
    let mut renderer = Renderer::new(None, cell, cell, &crate::hud::pictures(), Graphics::default());
    let start = std::time::Instant::now();
    renderer.fetch(std::array::from_fn(|n| cast.iter().any(|w| *w != Who::Neosae && *w as usize == n)), true);
    println!("모형을 올리기까지 {:.2}초", start.elapsed().as_secs_f32());
    let level = Level::of(Place::Roof);
    for late in ticks.split(',').map(|t| t.parse::<u32>().expect("--shot에는 틱 번호를 적어 주세요")) {
        let rows = (cast.len() * shots.len()).div_ceil(across) as u32;
        let mut sheet = RgbaImage::new(cell * across as u32, cell * rows);
        for (n, (who, shot)) in cast.iter().flat_map(|w| shots.iter().map(move |s| (*w, s))).enumerate() {
            let at = [n % across, n / across].map(|k| k as i64 * i64::from(cell));
            imageops::replace(&mut sheet, &renderer.capture(&frame(&level, who, shot, late, cell as f32)), at[0], at[1]);
        }
        sheet.save(format!("shot-{late}.png")).expect("그림을 저장할 수 없습니다");
    }
    true
}

/// 놀이에서와 똑같이 틱마다 움직여 그 순간까지 간다.
fn frame(level: &Level, who: Who, &(act, turn, near, more): &Shot, late: u32, cell: f32) -> Frame {
    let kin = &CAST[who as usize];
    let mut s = Stand { who, feet: Vec3::ZERO, facing: Vec3::NEG_Z, pose: act, since: 0 };
    let mut actor = Actor::new(&s);
    // 왼쪽 앞에 선 사람을 본다.
    let face = Some(Vec3::new(-2.5, 0.95, -2.5));
    for _ in 0..90 + late + more {
        if act == Act::Walk {
            s.feet.z -= 0.022 * kin.high.max(1.0);
        }
        actor.step(&s, face, act == Act::Talk, &|_, _| None);
    }
    let (mut instances, mut bones): (Vec<Instance>, _) = (vec![], vec![]);
    instances.push(instance(Shape::Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::ONE, SKY));
    instances.push(instance(Shape::Box, s.feet - Vec3::Y * 0.5, Quat::IDENTITY, Vec3::new(60.0, 1.0, 60.0), hex(0x5c574e).extend(1.0), PLAIN));
    instances.push(Instance { form: SOFT, ..instance(Shape::Cylinder, s.feet + Vec3::Y * 0.03, Quat::IDENTITY, Vec3::new(kin.shade, 0.02, kin.shade), hex(0x1c1a30).extend(0.5), PLAIN) });
    actor.draw(who, &mut Stage { out: &mut instances, bones: &mut bones }, (1.0, false));
    let names = &kit(who).bones;
    let head = actor.look(who, 1.0);
    let head = head.model.transform_point3(names.place(&actor.now.pose)[names.find("Head")].w_axis.truncate());
    // 키는 원점 높이의 세 배쯤이다. 큰 두 사람은 두 배 남짓이다.
    let tall = if kin.high > 1.0 { kin.high * 2.5 } else { kin.high * 3.2 };
    let (target, far, lens) = if near { (head + Vec3::Y * tall * 0.05, tall * 0.62, 30.0) } else { (s.feet + Vec3::Y * tall * 0.48, tall * 2.3, 30.0) };
    let eye = target + Quat::from_rotation_y(-turn.to_radians()) * Vec3::new(0.0, 0.03, -1.0) * far;
    instances.sort_by_key(Instance::order);
    Frame { views: vec![(Pose { lens, ..Pose::new(eye, target) }, (Vec2::ZERO, Vec2::splat(cell)))], heroes: [Vec4::ZERO; 3], instances, bones, ui: vec![], veil: None, under: 0, time: actor.clock, sky: sky(level, Some(0), false), mood: crate::hall::mood(level, Some(0)), lamps: vec![] }
}
