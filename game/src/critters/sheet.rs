//! 확인용 그림. 평평한 바닥에 정령을 세워 상태와 때마다 가까이서 찍고 한 장에 늘어놓는다.
//!
//! `--critters=Garden`: 넷을 줄마다, 여덟 상태를 칸마다. `--critters=Garden,Run`: 넷이 그 상태에서 움직이는 여섯 순간. `--critters=Garden,Turn`: 돌려 본 모습.
//! `--critters=FreshWater`: 하나의 모든 상태와 여섯 순간. `--shot=0,30`처럼 적으면 그 틱만큼 늦게 시작한 그림을 틱마다 한 장씩 남긴다.

use glam::{Quat, Vec2, Vec3, Vec4};
use image::{RgbaImage, imageops};
use sim::DT;
use sim::camera::Pose;
use sim::castle::{PLACES, Place};

use super::{ALL, Actor, Fact, Species, State};
use crate::hud::pictures;
use crate::models::{hex, instance, theme};
use crate::puppet::Stage;
use crate::render::{Frame, Renderer, SKY};
use crate::settings::Graphics;
use crate::shapes::Shape;

const CELL: u32 = 320;
const STEPS: u32 = 6;
const STATES: [State; 8] = [State::Idle, State::Notice, State::Run, State::Attack, State::Flinch, State::Sleep, State::Death, State::Wake];

/// 한 칸에 찍을 것. `turn`은 카메라가 앞에서 옆으로 돈 각도(도)다.
struct Shot {
    species: Species,
    state: State,
    /// 상태가 시작되고 흐른 틱.
    ticks: u32,
    turn: f32,
}

/// `k`번째 순간의 틱. 끝이 있는 상태는 고르게 나누고, 이어지는 것은 되풀이가 보일 만큼 띄운다.
fn moment(state: State, k: u32) -> u32 {
    match state {
        State::Run => 60 + k * 5,
        State::Idle => 60 + k * 25,
        State::Sleep => 4 + k * 30,
        // 납작해지는 것은 잠깐이다.
        State::Death => [3, 8, 11, 17, 26, 36][k as usize],
        _ => (state.long() / DT * (k as f32 + 0.5) / STEPS as f32) as u32 + 1,
    }
}

pub fn shoot(what: &str, ticks: &str) {
    let (name, state) = what.split_once(',').unwrap_or((what, ""));
    let wanted = STATES.into_iter().find(|s| format!("{s:?}").eq_ignore_ascii_case(state));
    let floor = PLACES.into_iter().find(|p| format!("{p:?}") == name && *p != Place::Hub);
    let mut four: Vec<Species> = ALL.into_iter().filter(|s| format!("{s:?}") == name).collect();
    if let Some(place) = floor {
        use sim::level::EnemyKind::*;
        four = [(Chaser, 0), (Chaser, 1), (Spiky, 0), (Spiky, 1)].map(|(kind, n)| super::pick(place, kind, n)).to_vec();
    }
    assert!(!four.is_empty(), "--critters에는 층이나 정령의 이름을 적어 주세요");
    let steps = |species, state| (0..STEPS).map(|k| Shot { species, state, ticks: moment(state, k), turn: 32.0 }).collect::<Vec<_>>();
    let rows: Vec<Vec<Shot>> = if state.eq_ignore_ascii_case("turn") {
        four.iter().map(|&species| (0..STEPS).map(|k| Shot { species, state: State::Idle, ticks: 60, turn: k as f32 * 60.0 }).collect()).collect()
    } else if let Some(state) = wanted {
        four.iter().map(|&species| steps(species, state)).collect()
    } else if floor.is_some() {
        four.iter().map(|&species| STATES.map(|state| Shot { species, state, ticks: moment(state, 2), turn: 32.0 }).into()).collect()
    } else {
        STATES.map(|state| steps(four[0], state)).into()
    };
    let renderer = Renderer::new(None, CELL, CELL, &pictures(), Graphics::default());
    for late in ticks.split(',').map(|t| t.parse::<u32>().expect("--shot에는 틱 번호를 적어 주세요")) {
        let mut sheet = RgbaImage::new(CELL * rows[0].len() as u32, CELL * rows.len() as u32);
        for (y, row) in rows.iter().enumerate() {
            for (x, shot) in row.iter().enumerate() {
                imageops::replace(&mut sheet, &renderer.capture(&frame(shot, late)), i64::from(CELL) * x as i64, i64::from(CELL) * y as i64);
            }
        }
        sheet.save(format!("shot-{late}.png")).expect("그림을 저장할 수 없습니다");
    }
}

/// 놀이에서와 똑같이 틱마다 움직여 그 순간까지 간다.
fn frame(shot: &Shot, late: u32) -> Frame {
    let bones = shot.species.bones();
    let state = shot.state;
    let ahead = Vec3::Z;
    let calm = Fact { alive: state != State::Wake, asleep: false, hp: 20.0, ..Fact::default() };
    let mut actor = Actor::new(shot.species, &bones, 5, std::f32::consts::PI, &calm);
    let mut fact = calm;
    // 기다리는 틱으로 숨과 출렁임을 가라앉히고 나서 일을 벌인다.
    for tick in 0..40 + late + shot.ticks {
        let go = tick.checked_sub(40 + late);
        match state {
            State::Run => fact.at += ahead * 4.0 * DT,
            State::Notice if go.is_some() => fact.prey = Some(ahead * 6.0),
            State::Attack => fact.hurt = (go == Some(0)).then_some(ahead),
            State::Flinch if go == Some(0) => fact.hp -= 5.0,
            State::Sleep if go.is_some() => (fact.alive, fact.asleep) = (false, true),
            State::Death if go.is_some() => fact.alive = false,
            State::Wake if go.is_some() => fact.alive = true,
            _ => {}
        }
        actor.step(&bones, &fact);
    }
    let (mut instances, mut matrices) = (vec![], vec![]);
    instances.push(instance(Shape::Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::ONE, SKY));
    let place = [Place::Garden, Place::Clock, Place::Crystal, Place::Heart][shot.species as usize / 4];
    let (material, color) = theme(place).floor;
    instances.push(instance(Shape::Box, Vec3::NEG_Y * 1.1, Quat::IDENTITY, Vec3::new(60.0, 1.0, 60.0), hex(color).extend(1.0), material));
    actor.draw(&bones, &mut Stage { out: &mut instances, bones: &mut matrices }, fact.at, Quat::IDENTITY, 1.0);
    if state == State::Sleep {
        // 막의 크기만 견줘 본다.
        let film = crate::anim::FILM * 2.0 * (1.0 + 0.7 * (1.0 - actor.mood.since * 5.0).max(0.0));
        instances.push(instance(Shape::Ball, fact.at + Vec3::Y * crate::anim::FILM_RISE, Quat::IDENTITY, Vec3::splat(film), hex(0xa8e6ff).extend(0.26), crate::render::BUBBLE));
    }
    instances.sort_by_key(crate::render::Instance::order);
    let eye = fact.at + Quat::from_rotation_y(shot.turn.to_radians()) * Vec3::new(0.0, 0.75, 2.5);
    Frame { views: vec![(Pose::new(eye, fact.at + Vec3::Y * 0.12), (Vec2::ZERO, Vec2::splat(CELL as f32)))], heroes: [Vec4::ZERO; 2], instances, bones: matrices, ui: vec![], veil: None, under: 0, time: actor.mood.clock, sky: crate::render::Sky::Evening, mood: crate::hall::Mood::OPEN, lamps: vec![], walls: vec![] }
}
