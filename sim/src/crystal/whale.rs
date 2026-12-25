//! 바닥 밑의 호수를 건네주는 유리 고래. 모두 등에 타면 가고, 수정 문 앞에서는 양옆의 종이 다 울리기를 기다린다.

use glam::{Vec2, Vec3};

use super::floor::{UNDER, at};
use crate::DT;
use crate::castle::Blade;
use crate::level::{Level, Look};
use crate::rooms::{bell, slide};
use crate::{RADIUS, World};

/// 호수의 폭의 반, 물의 높이, 나루와 고래 등의 높이.
pub const WIDE: f32 = 15.0;
pub const LAKE: f32 = -10.5;
pub const LOW: f32 = -9.0;
/// 나루의 동쪽 끝과, 나가는 문이 있는 높은 둑의 서쪽 끝.
pub const PIER: f32 = 14.0;
pub const LEDGE: f32 = 131.0;
/// 앞에서 기다리는 문의 x와 번호.
pub const GATES: [(f32, usize); 2] = [(52.0, 11), (84.0, 12)];
/// 고래의 가운데가 출발하는 곳과 물기둥을 타고 솟는 곳.
pub(super) const FROM: f32 = 22.0;
const TO: f32 = 123.5;
/// 등의 반쪽 크기.
pub const BACK: Vec2 = Vec2::new(7.0, 3.2);
/// 문 앞에서 멈추는 거리.
const NOSE: f32 = 12.0;
const SPEED: f32 = 9.0;
const RISE: f32 = 5.0;
/// 등 위로 이만큼은 함께 간다. 뛰어올라도 뒤에 남지 않는다.
const AIR: f32 = 7.0;

#[derive(Clone, Copy, Debug)]
pub struct Whale {
    pub block: usize,
    /// 지금 등의 윗면 가운데.
    pub pos: Vec3,
    pub speed: f32,
}

impl Whale {
    /// 등에 탔거나 등 위로 뛰어오른 자리인지.
    pub(super) fn bears(&self, p: Vec3) -> bool {
        let to = p - self.pos;
        to.x.abs() < BACK.x + 0.3 && to.z.abs() < BACK.y + 0.3 && (0.0..AIR).contains(&to.y)
    }

    /// 방의 서쪽 끝에서 잰 x.
    pub fn along(&self) -> f32 {
        self.pos.x - at(UNDER, 0.0, 0.0, 0.0).x
    }

    /// 다 솟아올라 둑에 닿았는지.
    pub fn done(&self) -> bool {
        self.pos.y >= 0.0
    }
}

pub(super) fn build(l: &mut Level) {
    let v = |x: f32, y: f32, z: f32| at(UNDER, x, y, z);
    // 위의 여섯 층은 좁고, 그 밑에 넓은 호수가 있다.
    for (from, to) in [
        (v(-1.0, -13.0, -WIDE), v(0.0, 5.3, WIDE)),
        (v(140.0, -13.0, -WIDE), v(141.0, 34.0, WIDE)),
        (v(80.0, 5.3, -WIDE), v(81.0, 46.0, WIDE)),
    ] {
        l.wall(from, to, Look::Prop);
    }
    l.lower(v(-0.5, 1.0, 0.0), LOW + 1.0);
    for side in [-1.0f32, 1.0] {
        let wall = |l: &mut Level, x: [f32; 2], y: [f32; 2], z: [f32; 2], look: Look| {
            let z = z.map(|z| z * side);
            l.wall(v(x[0], y[0], z[0].min(z[1])), v(x[1], y[1], z[0].max(z[1])), look);
        };
        wall(l, [-1.0, 81.0], [-13.0, 5.3], [WIDE, WIDE + 1.0], Look::Prop);
        wall(l, [81.0, 141.0], [-13.0, 34.0], [WIDE, WIDE + 1.0], Look::Prop);
        wall(l, [81.0, 141.0], [34.0, 60.0], [WIDE, WIDE + 1.0], Look::Unseen);
        wall(l, [0.0, 80.0], [5.3, 6.0], [5.0, WIDE], Look::Prop);
        for (x, _) in GATES {
            wall(l, [x - 0.8, x + 0.8], [-13.0, 5.3], [6.0, WIDE], Look::Prop);
        }
    }
    l.wall(v(0.0, -13.0, -8.0), v(PIER, LOW, 8.0), Look::Prop);
    l.wall(v(LEDGE, -13.0, -8.0), v(140.0, 0.0, 8.0), Look::Prop);
    for (x, group) in GATES {
        // 앞의 문은 낮은 굴의 천장까지, 뒤의 문은 큰 방의 문이다.
        let gate = l.wall(v(x - 0.4, -13.0, -6.0), v(x + 0.4, 5.3, 6.0), Look::Gate(group));
        slide(l, group, gate, Vec3::NEG_Y * 19.0, true);
        l.wall(v(x - 0.8, 5.3, -6.0), v(x + 0.8, if x > 80.0 { 12.0 } else { 6.0 }, 6.0), if x > 80.0 { Look::Prop } else { Look::Unseen });
        for side in [-1.0, 1.0] {
            l.switches.push(bell(group, v(x - NOSE + 1.0, LOW + 0.8, side * 10.0), None));
        }
        // 문을 지나면 좌우로 오가는 톱니를 뛰어넘는다.
        for (n, far) in [9.0, 17.0].into_iter().enumerate() {
            let y = LOW + 0.8;
            l.floor_mut().blades.push(Blade { from: v(x + far, y, -5.0), to: v(x + far, y, 5.0), period: 200, phase: n as f32 * 0.5, radius: 0.8, lamp: None, frost: Default::default() });
        }
    }
    let pos = v(FROM, LOW, 0.0);
    let block = l.wall(pos - Vec3::new(BACK.x, 0.6, BACK.y), pos + Vec3::new(BACK.x, 0.0, BACK.y), Look::Unseen);
    l.floor_mut().whale = Some(Whale { block, pos, speed: 0.0 });
}

impl World {
    /// 고래를 한 틱 움직인다.
    pub(crate) fn step_whale(&mut self) {
        let Some(old) = self.level.floor.as_ref().and_then(|f| f.whale) else { return };
        let mut whale = old;
        let near = |p: Vec3| (p - old.pos).x.abs() < 140.0;
        let here: Vec<_> = self.players.iter().flatten().filter(|p| near(p.pos)).collect();
        if here.is_empty() || old.done() {
            return;
        }
        // 공기방울에 든 사람은 등으로 돌아올 사람이다.
        let aboard = |p: &&crate::Player| old.bears(if p.active() { p.pos } else { p.safe });
        // 등을 비우고 떠났는데 나루에 사람이 남았으면 데리러 돌아간다.
        let left = here.iter().any(|p| !aboard(p) && p.pos.x < old.pos.x - BACK.x - 3.0);
        let goal = if here.iter().all(aboard) { SPEED } else if left { -SPEED } else { 0.0 };
        whale.speed += (goal - old.speed).clamp(-0.2, 0.2);
        let shut = GATES.into_iter().find(|&(x, group)| old.along() < x && !self.level.gates.iter().any(|g| g.group == group && g.t >= 1.0));
        let [first, last] = [FROM, shut.map_or(TO, |(x, _)| x - NOSE)].map(|x| at(UNDER, x, 0.0, 0.0).x);
        whale.pos.x = (old.pos.x + whale.speed * DT).clamp(first, last.max(first));
        if whale.pos.x == old.pos.x {
            whale.speed = 0.0;
            if whale.along() >= TO && goal > 0.0 {
                whale.pos.y = (old.pos.y + RISE * DT).min(0.0);
            }
        }
        let by = whale.pos - old.pos;
        for p in self.players.iter_mut().flatten() {
            if p.active() && old.bears(p.pos) {
                p.pos += by;
                if p.ground.is_some() {
                    p.safe = p.pos.with_y(whale.pos.y + RADIUS);
                }
            } else if old.bears(p.safe) {
                p.safe += by;
            }
        }
        self.level.blocks[whale.block].center += by;
        self.level.floor_mut().whale = Some(whale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::Place;
    use crate::crystal::floor;
    use crate::{Input, World};

    fn lake(who: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Crystal));
        w.story = false;
        who.iter().for_each(|&i| w.join(i));
        who.iter().for_each(|&i| put(&mut w, i, at(UNDER, 10.0, LOW + RADIUS, i as f32 * 2.0 - 1.0)));
        w
    }

    fn put(w: &mut World, i: usize, to: Vec3) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.prev_pos, p.safe, p.vel) = (to, to, to, Vec3::ZERO);
    }

    fn whale(w: &World) -> Whale {
        w.level.floor.as_ref().unwrap().whale.unwrap()
    }

    /// 혼자여도 둘이어도, 늦게 출발해도 자동 입력이 고래를 타고 둑까지 간다.
    #[test]
    fn the_whale_carries_everyone_to_the_ledge() {
        for who in [&[0][..], &[1], &[0, 1]] {
            for late in [0, 40, 95] {
                let mut w = lake(who);
                (0..late).for_each(|_| w.step([Input::default(); 2]));
                let there = |w: &World| who.iter().all(|&i| w.players[i].as_ref().unwrap().pos.x > at(UNDER, LEDGE, 0.0, 0.0).x);
                let took = (0..60 * 60).take_while(|_| { w.step([floor::bot(&w, 0), if who.contains(&1) { floor::bot(&w, 1) } else { Input::default() }].map(|i| Input { special: false, ..i })); !there(&w) }).count();
                println!("고래 {who:?} {late}: {:.1}초, 떨어짐 {}", took as f32 / 60.0, w.falls);
                assert!(took < 60 * 40, "{who:?} {late} {:?}", whale(&w));
            }
        }
    }

    /// 하나라도 타지 않으면 떠나지 않고, 달리는 고래에서 떨어진 사람은 고래의 등으로 돌아온다.
    #[test]
    fn the_whale_waits_and_takes_the_fallen_back() {
        let mut w = lake(&[0, 1]);
        let back = whale(&w).pos;
        put(&mut w, 0, back + Vec3::Y * RADIUS);
        (0..90).for_each(|_| w.step([Input::default(); 2]));
        assert_eq!(whale(&w).pos, back);
        put(&mut w, 1, back + Vec3::new(1.0, RADIUS, 1.0));
        (0..60).for_each(|_| w.step([Input::default(); 2]));
        assert!(whale(&w).pos.x > back.x + 2.0);
        let p = w.players[1].as_mut().unwrap();
        p.pos.z += 7.0;
        p.prev_pos = p.pos;
        for _ in 0..240 {
            w.step([Input::default(); 2]);
        }
        assert_eq!(w.falls, 1);
        assert!((0..2).all(|i| whale(&w).bears(w.players[i].as_ref().unwrap().pos)));
    }

    /// 고래가 멀리 간 뒤 나루에서 다시 시작한 사람이 있으면, 빈 고래가 데리러 돌아온다.
    #[test]
    fn an_empty_whale_comes_back_for_whoever_is_left() {
        let mut w = lake(&[0]);
        let block = whale(&w).block;
        w.level.floor_mut().whale.as_mut().unwrap().pos.x += 15.0;
        w.level.blocks[block].center.x += 15.0;
        (0..60 * 5).for_each(|_| w.step([Input::default(); 2]));
        assert_eq!(whale(&w).along(), FROM);
    }
}
