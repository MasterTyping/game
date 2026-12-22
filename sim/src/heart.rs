//! 꼭대기 "성의 심장".

use glam::Vec3;

use crate::boss::{Arena, Boss};
use crate::castle::{Place, sees_enemy, walk};
use crate::level::Level;
use crate::rpg::Element;
use crate::story::Line;
use crate::{Input, World};

pub(crate) const ENTER: &[Line] = &[];
pub(crate) const BOSS: &[Line] = &[];
pub(crate) const WON: &[Line] = &[];
pub(crate) const ENDING: &[Line] = &[];

pub(crate) fn level() -> Level {
    let mut l = Level::shell(Place::Heart, &[-6.0, 20.0, 46.0], &[], 42.0);
    let floor = l.floor_mut();
    floor.camps = vec![Vec3::new(3.0, 0.0, -3.0)];
    floor.boss = Some(Boss::new(Place::Heart, Vec3::new(42.0 - 8.0, 1.5, 0.0), 1.5, 200.0));
    l
}

pub(crate) fn attack(b: &mut Boss, a: &mut Arena) {
    let prey = a.nearest(b.pos);
    b.face(prey);
    if b.ticks.is_multiple_of(90) {
        a.orb(b.pos, b.facing * 9.0, 0.5);
    }
}

pub(crate) fn bot(w: &World, i: usize) -> Input {
    let goal = Vec3::new(42.0 + 1.0, 0.0, if i == 0 { -1.0 } else { 1.0 });
    Input { stick: walk(w, i, goal), attack: sees_enemy(w, i), ..Default::default() }
}

/// 체력이 줄 때마다 약점이 바뀐다.
pub(crate) fn weakness(b: &Boss) -> Element {
    match b.hp / b.max {
        x if x > 0.66 => Element::Gust,
        x if x > 0.33 => Element::Magnet,
        _ => Element::Root,
    }
}
