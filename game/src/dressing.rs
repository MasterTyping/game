//! 방을 채우는 소품. 방의 모양을 읽어 놓을 자리를 찾고, 무엇을 놓을지는 층마다 정한다. 부딪힘은 없다.
//!
//! 길, 장치, 문, 적의 자리는 비운다. 배치가 바뀌어도 자리는 다시 찾으므로 좌표를 적지 않는다.

mod clock;
mod crystal;
mod garden;
mod heart;

use glam::{Quat, Vec3};
use sim::camera::View;
use sim::castle::{Floor, Place};
use sim::level::{Block, Level, Look};
use std::f32::consts::TAU;

use crate::models::random;
use crate::render::Instance;

/// 소품 하나가 설 자리.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// 바닥이나 벽에 닿는 점. 천장 자리는 천장에 닿는 점이다.
    pub at: Vec3,
    /// 벽에서 방 쪽으로, 단의 끝에서 바깥으로 향하는 수평 방향. 바닥 자리는 남쪽이다.
    pub out: Vec3,
    /// 놓아도 사람과 길을 가리지 않는 높이. 천장 자리는 늘어뜨려도 되는 길이다.
    pub high: f32,
    /// 자리마다 다른 0~1의 값. 배치가 같으면 늘 같다.
    pub luck: f32,
}

impl Spot {
    /// 모형의 +z가 `out`을 보게 한다.
    pub fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.out.x.atan2(self.out.z))
    }

    /// `luck`에서 갈라져 나온 다른 0~1의 값.
    pub fn roll(&self, salt: u32) -> f32 {
        random((self.luck * 1e6) as u32 ^ salt.wrapping_mul(7919))
    }

    pub fn spin(&self) -> Quat {
        Quat::from_rotation_y(self.roll(1) * TAU)
    }
}

/// 한 방의 자리. 모두 서로 1m쯤 떨어져 있고 차례는 서쪽에서 동쪽이다.
#[derive(Default)]
pub struct Spots {
    /// 벽 밑. 벽은 `out`의 반대쪽이다.
    pub feet: Vec<Spot>,
    /// 벽에서 떨어진 빈 바닥. 낮은 것만 놓는다. 보스의 무대에는 없다.
    pub ground: Vec<Spot>,
    /// 단이나 바닥이 끊기는 모서리.
    pub brinks: Vec<Spot>,
    /// 머리 위를 덮은 것의 밑면.
    pub roofs: Vec<Spot>,
}

/// 방에 소품을 놓는다. `rooms`의 방만 채운다.
pub fn dress(out: &mut Vec<Instance>, level: &Level, room: Option<usize>) {
    let Some(floor) = &level.floor else { return };
    for n in (0..floor.visited.len()).filter(|n| room.is_none_or(|r| r == *n)) {
        let spots = Spots::of(level, floor, n);
        if std::env::var_os("DRESS_SPOTS").is_some() {
            show(out, &spots);
        }
        match floor.place {
            Place::Hub | Place::Garden | Place::Rooms | Place::Shop => garden::dress(out, &spots, floor.place),
            Place::Clock => clock::dress(out, &spots),
            Place::Crystal => crystal::dress(out, &spots),
            Place::Heart => heart::dress(out, &spots),
        }
    }
}

/// 축에 나란한 상자.
#[derive(Clone, Copy)]
struct Bounds {
    low: Vec3,
    high: Vec3,
}

impl Bounds {
    fn of(center: Vec3, half: Vec3) -> Self {
        Self { low: center - half, high: center + half }
    }

    fn holds(&self, p: Vec3, margin: f32) -> bool {
        p.cmpgt(self.low - margin).all() && p.cmplt(self.high + margin).all()
    }

    fn wide(self, by: Vec3) -> Self {
        Self { low: self.low - by, high: self.high + by }
    }
}

fn bounds(b: &Block) -> Bounds {
    let turn = glam::Mat3::from_quat(b.rot);
    Bounds::of(b.center, turn.x_axis.abs() * b.half.x + turn.y_axis.abs() * b.half.y + turn.z_axis.abs() * b.half.z)
}

/// 늘 제자리에 있고 소품을 받칠 수 있는 것.
fn still(level: &Level, n: usize, b: &Block) -> bool {
    let moves = level.gates.iter().any(|g| g.block == n) || level.floor.as_ref().is_some_and(|f| f.movers.iter().any(|m| m.block == n) || f.sprouts.iter().any(|s| s.block == n));
    matches!(b.look, Look::Floor | Look::Prop) && !moves && (b.rot * Vec3::Y).y > 0.999
}

/// 소품이 가리거나 헷갈리게 하면 안 되는 자리들.
fn busy(level: &Level, floor: &Floor) -> Vec<Bounds> {
    let mut out = vec![];
    // `wide`는 옆으로, 위로는 사람 키만큼 비운다.
    let mut point = |p: Vec3, wide: f32| out.push(Bounds::of(p, Vec3::new(wide, 2.5, wide)));
    floor.doors.iter().for_each(|d| point(d.pos, 2.8));
    floor.passages.iter().flat_map(|p| p.ends).for_each(|(at, way)| [0.0, 2.0].into_iter().for_each(|far| point(at + way * far, 2.4)));
    level.switches.iter().for_each(|s| [s.pos, s.solo_pos].into_iter().for_each(|p| point(p, 1.8)));
    level.crates.iter().for_each(|c| point(c.home, 1.4));
    level.boards.iter().for_each(|b| point(b.pos, 2.4));
    level.signs.iter().for_each(|s| point(s.pos, 2.4));
    level.hooks.iter().for_each(|h| point(h.pos, 1.2));
    level.enemies.iter().for_each(|e| point(e.home, 1.2));
    level.fruits.iter().for_each(|f| point(f.pos, 0.9));
    floor.coins.iter().for_each(|&c| point(c, 0.7));
    floor.key.iter().for_each(|&k| point(k, 1.2));
    floor.goods.iter().for_each(|g| point(g.pos, 2.0));
    floor.finds.iter().for_each(|f| point(f.0, 1.5));
    floor.camps.iter().for_each(|&c| point(c, 1.6));
    floor.folks.iter().for_each(|f| point(f.pos, 2.0));
    floor.winds.iter().for_each(|w| out.push(Bounds::of(w.pos, Vec3::new(w.radius + 0.5, w.height, w.radius + 0.5))));
    for d in &floor.drops {
        out.push(Bounds { low: d.top.with_y(d.floor), high: d.top }.wide(Vec3::splat(1.6)));
    }
    for (a, b, wide) in floor.blades.iter().map(|b| (b.from, b.to, b.radius + 0.6)) {
        out.push(Bounds { low: a.min(b), high: a.max(b) }.wide(Vec3::splat(wide)));
    }
    let half = |block: usize| level.blocks[block].half.max_element().min(6.0);
    for (a, b, wide) in floor.movers.iter().map(|m| (m.from, m.to, half(m.block))).chain(floor.sprouts.iter().map(|s| (s.low, s.high, half(s.block)))).chain(level.gates.iter().map(|g| (g.closed, g.open, half(g.block)))) {
        out.push(Bounds { low: a.min(b), high: a.max(b) }.wide(Vec3::splat(wide + 0.8)));
    }
    for n in &floor.nets {
        out.push(Bounds { low: Vec3::new(n.low.x, n.top - 1.0, n.low.y), high: Vec3::new(n.high.x, n.top + 1.0, n.high.y) });
    }
    level.brambles.iter().for_each(|b| out.push(Bounds { low: b.low, high: b.high }.wide(Vec3::splat(0.5))));
    // 쏘거나 부딪혀야 하는 벽과 숨은 것은 눈에 띄어야 한다.
    let shown = |b: &&Block| !matches!(b.look, Look::Floor | Look::Prop | Look::Hedge | Look::Unseen | Look::Slope);
    level.blocks.iter().filter(shown).for_each(|b| out.push(bounds(b).wide(Vec3::splat(0.9))));
    out
}

const STEP: f32 = 1.0;
/// 사람이 지나갈 만큼 떨어진 높이.
const HEADROOM: f32 = 2.6;

impl Spots {
    fn of(level: &Level, floor: &Floor, room: usize) -> Self {
        let [west, east] = floor.span(room);
        let [north, south] = level.deep(room);
        let near = |b: &Bounds| b.high.x > west - 1.5 && b.low.x < east + 1.5;
        let solid: Vec<(Bounds, bool)> = level
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, b)| !matches!(b.look, Look::Unseen | Look::Ghost) && b.half.y > 0.0)
            .map(|(n, b)| (bounds(b), still(level, n, b)))
            .filter(|(b, _)| near(b))
            .collect();
        let busy: Vec<Bounds> = busy(level, floor).into_iter().filter(near).collect();
        let arena = floor.boss.as_ref().is_some_and(|b| floor.room(b.home) == room);
        let covered = |p: Vec3, margin: f32| solid.iter().any(|(b, _)| b.holds(p, margin));
        // 이 바로 밑에 디딜 곳이 있는지
        let ground = |p: Vec3, down: f32| solid.iter().any(|(b, _)| p.x > b.low.x && p.x < b.high.x && p.z > b.low.z && p.z < b.high.z && b.high.y <= p.y && b.high.y > p.y - down);
        let mut spots = Self::default();
        for &(top, _) in solid.iter().filter(|(b, still)| *still && b.high.x - b.low.x > 1.6 && b.high.z - b.low.z > 1.6) {
            let (from, to) = (Vec3::new(top.low.x.max(west), 0.0, top.low.z.max(north)), Vec3::new(top.high.x.min(east), 0.0, top.high.z.min(south)));
            let (columns, rows) = (((to.x - from.x) / STEP) as u32, ((to.z - from.z) / STEP) as u32);
            for n in 0..columns * rows {
                let at = Vec3::new(from.x + ((n / rows) as f32 + 0.5) * STEP, top.high.y, from.z + ((n % rows) as f32 + 0.5) * STEP);
                if covered(at + Vec3::Y * 0.4, 0.0) || busy.iter().any(|b| b.holds(at + Vec3::Y * 0.5, 0.0)) {
   continue;
                }
                let luck = random((at.x * 97.0) as i32 as u32 ^ ((at.z * 89.0) as i32 as u32) << 11 ^ ((at.y * 83.0) as i32 as u32) << 21);
                let above = floor.zones.iter().find(|z| Bounds { low: z.low, high: z.high }.holds(at + Vec3::Y, 0.0)).map(|z| z.view);
                let roof = solid.iter().filter(|(b, _)| b.holds(at.with_y(b.low.y + 0.01), 0.0) && b.low.y > at.y + 0.5).map(|(b, _)| b.low.y).min_by(f32::total_cmp);
                let free = roof.map_or(12.0, |y| y - at.y);
                let mut walled = false;
                for out in [Vec3::Z, Vec3::X, Vec3::NEG_X, Vec3::NEG_Z] {
   let foot = at + Vec3::Y * 0.3;
   // 벽까지의 거리가 가장 가까운 것
   let hit = |(b, still): &(Bounds, bool)| {
       let face = if out.x + out.z > 0.0 { b.high } else { b.low };
       let gap = (foot - face).dot(out);
       (*still && (0.0..STEP).contains(&gap) && b.holds(foot - out * (gap + 0.05), 0.0)).then_some((gap, b.high.y))
   };
   let Some((gap, wall)) = solid.iter().filter_map(hit).min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
   walled = true;
   // 남쪽 벽에 기댄 것은 카메라와 사람 사이에 선다. 위에서 보는 방에서는 무엇이든 낮아야 한다.
   let limit = match above {
       Some(View::Top(_)) => 1.2,
       _ if out == Vec3::NEG_Z => 0.5,
       _ => 12.0,
   };
   spots.feet.push(Spot { at: at - out * gap, out, high: (wall - at.y).min(free).min(limit), luck });
                }
                for out in [Vec3::Z, Vec3::X, Vec3::NEG_X, Vec3::NEG_Z] {
   let past = at + out * STEP;
   if !covered(past + Vec3::Y * 0.4, 0.0) && !ground(past + Vec3::Y * 0.1, 1.2) {
       let edge = if out.x + out.z > 0.0 { top.high } else { top.low };
       spots.brinks.push(Spot { at: at + out * (edge - at).dot(out), out, high: 0.4, luck });
   }
                }
                if !walled && !arena {
   spots.ground.push(Spot { at, out: Vec3::Z, high: 0.45, luck });
                }
                if let Some(roof) = roof.filter(|y| y - at.y > HEADROOM + 0.5) {
   spots.roofs.push(Spot { at: at.with_y(roof), out: Vec3::Z, high: roof - at.y - HEADROOM, luck });
                }
            }
        }
        for list in [&mut spots.feet, &mut spots.ground, &mut spots.brinks, &mut spots.roofs] {
            list.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
        }
        spots
    }
}

/// `DRESS_SPOTS=1`이면 찾은 자리를 색 막대로 보여 준다. 벽 밑은 빨강, 바닥은 초록, 모서리는 파랑, 천장은 노랑이다.
fn show(out: &mut Vec<Instance>, spots: &Spots) {
    use crate::models::{Rig, hex};
    use crate::shapes::Shape;
    for (list, color, up) in [(&spots.feet, 0xff2020, 1.0), (&spots.ground, 0x20ff20, 1.0), (&spots.brinks, 0x2040ff, 1.0), (&spots.roofs, 0xffe020, -1.0)] {
        for s in list {
            let tall = s.high.min(3.0);
            let mut rig = Rig { material: crate::render::GLOW, ..Rig::new(out, s.at, s.turn()) };
            rig.turned(Shape::Box, Vec3::Y * up * tall / 2.0, Quat::IDENTITY, Vec3::new(0.12, tall, 0.12), hex(color));
            rig.turned(Shape::Box, Vec3::new(0.0, up * 0.1, 0.25), Quat::IDENTITY, Vec3::new(0.06, 0.06, 0.5), hex(color));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::castle::PLACES;

    fn rooms() -> impl Iterator<Item = (Place, Level, usize)> {
        PLACES.into_iter().chain([Place::Rooms, Place::Shop]).flat_map(|place| {
            let level = Level::of(place);
            let count = level.floor.as_ref().unwrap().visited.len();
            (0..count).map(move |n| (place, Level::of(place), n))
        })
    }

    #[test]
    fn spots_leave_the_way_and_the_devices_free() {
        for (place, level, n) in rooms() {
            let floor = level.floor.as_ref().unwrap();
            let spots = Spots::of(&level, floor, n);
            assert!(spots.feet.len() + spots.brinks.len() > 8, "{place:?} {n}번 방이 비었다");
            let busy = busy(&level, floor);
            for s in spots.feet.iter().chain(&spots.ground).chain(&spots.brinks) {
                assert!((s.out.length() - 1.0).abs() < 1e-3 && (0.0..=1.0).contains(&s.luck) && s.high > 0.0, "{place:?} {s:?}");
                for d in &floor.doors {
   assert!(s.at.distance(d.pos) > 1.8, "{place:?} {n} 문 앞 {s:?}");
                }
            }
            for s in &spots.ground {
                assert!(!busy.iter().any(|b| b.holds(s.at + Vec3::Y * 0.5, 0.0)), "{place:?} {n} {s:?}");
            }
        }
    }

    #[test]
    fn every_room_is_dressed_within_budget() {
        let meshes = crate::shapes::build();
        for (place, level, n) in rooms() {
            let mut out = vec![];
            let start = std::time::Instant::now();
            dress(&mut out, &level, Some(n));
            let took = start.elapsed().as_secs_f32() * 1000.0;
            let triangles: usize = out.iter().map(|i| meshes.ranges[i.shape as usize].len() / 3).sum();
            println!("{place:?} {n}: 소품 {}개, 삼각형 {triangles}개, {took:.1}ms", out.len());
            assert!(out.len() < 3000 && triangles < 1_500_000, "{place:?} {n}: {} {triangles}", out.len());
            assert!(out.iter().all(|i| i.model.is_finite() && i.color.is_finite()), "{place:?} {n}");
        }
    }
}
