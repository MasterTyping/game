//! 정원과 극장에 새로 짓는 장치의 모형과 그림과 소리. 칸마다의 뜻은 `crate::works::Works`에 있다.

use glam::Vec3;
use sim::World;

use crate::render::Instance;
use crate::works::Works;

pub const WORKS: Works = Works { kits: &[], standing: &[], plain: &[], jutting: &[], scene, cue, sounds: &[] };

fn scene(_out: &mut Vec<Instance>, _world: &World, _time: f32, _t: f32) {}

fn cue(_out: &mut Vec<Instance>, _at: Vec3, _n: u8, _age: f32, _seed: u32) {}
