//! 층을 고르는 "성의 안뜰".

use glam::Vec3;

use crate::castle::{Door, Floor, Place, walk};
use crate::level::Level;
use crate::rpg::Ware;
use crate::{Input, World, chat};

pub(crate) fn level() -> Level {
    let mut l = Level::shell(Place::Hub, &[0.0, 38.0], &[], 34.0);
    let v = Vec3::new;
    let door = |to, x| Door { to, pos: v(x, 0.0, -3.6), hidden: None };
    l.add_fruit(v(3.0, 0.8, 5.0), true);
    let floor = l.floor_mut();
    *floor = Floor {
        doors: vec![door(Place::Garden, 7.0), door(Place::Clock, 14.5), door(Place::Crystal, 22.0), door(Place::Heart, 31.0), door(Place::Shop, 2.6)],
        wares: vec![(Ware::Lens, 5), (Ware::Boots, 10), (Ware::Basket, 15), (Ware::Cake, 30)],
        camps: vec![v(2.5, 0.0, 2.6)],
        folks: chat::keeper(v(13.5, 0.0, 3.5)),
        ..floor.clone()
    };
    l
}

/// 아직 깨지 않은 층의 문으로 간다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let next = floor.doors.iter().find(|d| !w.party.cleared.contains(&d.to)).unwrap_or(&floor.doors[3]);
    let goal = next.pos + v2(if i == 0 { -0.8 } else { 0.8 });
    let near = goal.distance(p.pos) < 1.4;
    Input { stick: walk(w, i, goal), special: i == 0 && near && w.tick % 30 < 2, ..Default::default() }
}

fn v2(x: f32) -> Vec3 {
    Vec3::new(x, 0.0, 1.0)
}
