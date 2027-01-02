//! 보스를 이기면 하늘에서 떨어지는, 상이 든 등롱. 밑에서 뛰어 치면 튀어 오르고, 박힐 때 보이는 상을 받는다.

use glam::Vec3;

use crate::rpg::Event;
use crate::{DT, GRAVITY, World};

/// 나타나는 높이와 내려오는 속도.
const HIGH: f32 = 18.0;
const SINK: f32 = 5.5;
/// 치면 4.3 m 튀어 오른다.
const POP: f32 = 16.0;
/// 몸의 중심이 이만큼 가까우면 닿는다.
const REACH: f32 = 1.3;
/// 박혔을 때 바닥에서 판의 가운데까지.
pub const TALL: f32 = 1.3;
/// 이만큼 지나면 튀지 않고 박힌다.
const LIMIT: u32 = 15 * 60;
/// 번갈아 쳐서 더 받는 동전의 한도. 혼자면 이어 치기만 해도 받는다.
const RELAY: u32 = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prize {
    Coins(u32),
    Xp(u32),
    /// 둘 다 성장 점수 하나. 층마다 한 번만 받는다.
    Point,
}

/// 친 횟수마다 보이는 상. 더 치면 마지막 셋을 되풀이한다.
const PRIZES: [Prize; 9] = {
    use Prize::*;
    [Coins(5), Xp(15), Coins(8), Coins(10), Point, Xp(40), Coins(18), Point, Xp(80)]
};

#[derive(Clone, Debug)]
pub struct Sign {
    pub pos: Vec3,
    pub prev_pos: Vec3,
    /// 박힐 바닥의 높이.
    pub foot: f32,
    rise: f32,
    pub ticks: u32,
    pub hits: u32,
    /// 지금 앞면. 박힌 뒤에는 받은 상이다.
    pub prize: Prize,
    /// 마지막으로 친 때. 치면 판이 돈다.
    pub hit_at: u32,
    last: Option<usize>,
    relay: u32,
    /// 떨어질 때 돌지 않는 화면이 볼 쪽. 가운데에 선 것이 사람과 상을 가리지 않는다.
    pub(crate) view: Vec3,
}

impl World {
    /// 속에 보이는 상. 성장 점수를 이미 받은 층에서는 동전이 대신 나온다.
    fn prize(&self, hits: u32) -> Prize {
        let n = hits as usize;
        match PRIZES[if n < PRIZES.len() { n } else { 6 + n % 3 }] {
            Prize::Point if self.party.signs.contains(&self.place()) => Prize::Coins(12),
            prize => prize,
        }
    }

    pub(crate) fn step_sign(&mut self) {
        let waiting = |f: &&crate::castle::Floor| !f.signed && f.boss.as_ref().is_some_and(|b| b.hp <= 0.0);
        if self.talk.is_some() || self.level.floor.as_ref().filter(waiting).is_none() {
            return;
        }
        let solo = self.solo();
        let Some(mut sign) = self.level.floor_mut().sign.take().or_else(|| self.drop_sign()) else { return };
        sign.ticks += 1;
        sign.prev_pos = sign.pos;
        sign.rise = (sign.rise - GRAVITY * DT).max(-SINK);
        sign.pos.y += sign.rise * DT;
        let hitter = (0..2).find(|&i| self.players[i].as_ref().is_some_and(|p| p.active() && p.vel.y > 0.0 && p.pos.distance(sign.pos) < REACH));
        if let Some(i) = hitter.filter(|_| sign.rise < 0.0 && sign.ticks < LIMIT) {
            sign.relay += u32::from(sign.last.is_some_and(|last| solo || last != i) && sign.relay < RELAY);
            (sign.rise, sign.last, sign.hit_at) = (POP, Some(i), sign.ticks);
            sign.hits += 1;
            sign.prize = self.prize(sign.hits);
            self.notify(Event::Knock(sign.hits), sign.pos);
        }
        if sign.rise < 0.0 && sign.pos.y <= sign.foot + TALL {
            sign.pos.y = sign.foot + TALL;
            sign.prev_pos = sign.pos;
            let prize = sign.prize;
            self.party.purse += sign.relay;
            self.notify(Event::Prize(prize, sign.relay), sign.pos);
            match prize {
                Prize::Coins(coins) => self.party.purse += coins,
                Prize::Xp(xp) => self.gain(xp),
                Prize::Point => {
                    self.party.signs.push(self.place());
                    self.heroes.iter_mut().for_each(|h| h.points += 1);
                }
            }
            self.level.floor_mut().signed = true;
        }
        self.level.floor_mut().sign = Some(sign);
    }

    /// 보스 방에 사람이 있으면 가까운 사람의 3 m(비좁으면 6 m) 옆 위에 나타난다. 그래도 자리가 없으면 보스가 있던 자리고, 거기도 비었으면 사람이 선 자리다.
    fn drop_sign(&mut self) -> Option<Sign> {
        let floor = self.level.floor.as_ref()?;
        let boss = floor.boss.as_ref()?;
        let home = boss.home;
        let west = floor.span(floor.room(home))[0];
        let near = |p: &Vec3| p.with_y(0.0).distance_squared(home.with_y(0.0));
        let from = self.players.iter().flatten().filter(|p| p.active() && p.pos.x > west + 1.0).map(|p| p.pos).min_by(|a, b| near(a).total_cmp(&near(b)))?;
        let floor_center = floor.stage.center;
        // 진 보스가 아직 서 있으면 화면에서 옆으로 비켜 떨어져야 가려지지 않는다.
        let clear = |spot: &Vec3| (spot.x - boss.pos.x).abs() > boss.radius + 2.5;
        // 위에 다른 단이 있으면 밑에서 칠 수 없다.
        let foot = |p: Vec3| {
            let high = p.with_y(home.y + 6.0);
            self.level.ground_below(high).map(|g| high - Vec3::Y * g.dist)
        };
        // 뛰거나 날면서 이겼어도 발밑의 바닥과 견준다.
        let floor_y = foot(from)?.y;
        // 너새의 무대에서는 가운데의 돌 밑동에 걸치지 않는다.
        let bare = |spot: &Vec3| floor.place != crate::castle::Place::Roof || floor.stage.posts.iter().all(|(c, r)| (*spot - *c).with_y(0.0).length() > r + 1.5);
        let flat = |spot: &Vec3| bare(spot) && (spot.y - floor_y).abs() < 0.5 && spot.x > west + 1.5 && self.level.firm(*spot);
        let around = |reach: f32| {
            let spots = (0..8).filter_map(|n| foot(from + glam::Quat::from_rotation_y(n as f32 * std::f32::consts::FRAC_PI_4) * Vec3::X * reach));
            spots.filter(flat).filter(clear).min_by(|a, b| near(a).total_cmp(&near(b)))
        };
        let spot = around(3.0).or_else(|| around(6.0)).or_else(|| foot(home)).or_else(|| foot(from))?;
        let pos = spot + Vec3::Y * HIGH;
        self.notify(Event::Whistle, pos);
        let spots: Vec<Vec3> = self.players.iter().flatten().map(|p| p.pos).chain([spot]).collect();
        let view = floor_center.map_or(Vec3::X, |c| clearest(c, &spots));
        Some(Sign { view, pos, prev_pos: pos, foot: spot.y, rise: 0.0, ticks: 0, hits: 0, prize: self.prize(0), hit_at: 0, last: None, relay: 0 })
    }
}

/// 둥근 무대의 가운데 `c`에 선 것이 `spots`를 가장 덜 가리는 쪽. 비슷하면 늘 보던 동쪽에 가깝다.
fn clearest(c: Vec3, spots: &[Vec3]) -> Vec3 {
    let cost = |dir: Vec3| {
        let hidden = spots.iter().map(|&p| {
            let to = (c - p).with_y(0.0);
            let near = to.dot(-dir).max(0.0);
            (6.0 - (to + dir * near).length()).max(0.0)
        });
        // 멀리 떨어진 둘은 앞뒤가 아니라 옆으로 벌려 본다.
        let deep = spots.iter().map(|p| p.dot(dir));
        let spread = deep.clone().fold(f32::MIN, f32::max) - deep.fold(f32::MAX, f32::min);
        hidden.sum::<f32>() + 0.15 * spread + 0.3 * dir.angle_between(Vec3::X)
    };
    (0..24).map(|n| glam::Quat::from_rotation_y(n as f32 * std::f32::consts::TAU / 24.0) * Vec3::X).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Input, RADIUS};
    use crate::castle::Place;
    use crate::level::Level;

    /// 보스를 막 이긴 방. 사람은 보스가 있던 자리에 선다.
    fn won(place: Place, players: usize) -> World {
        let mut w = World::new(Level::of(place));
        (0..players).for_each(|i| w.join(i));
        let floor = w.level.floor_mut();
        let boss = floor.boss.as_mut().unwrap();
        (boss.awake, boss.hp) = (floor.stage.fields.is_empty(), 0.0);
        // 옮겨 다니는 무대는 마지막 자리에서 이긴다. 섬들이 다 놓인 뒤다.
        let last = floor.stage.field(floor.stage.rest.saturating_sub(1)).map(|f| (f.mid, f.start()));
        if let Some((mid, _)) = last {
            boss.home = mid + Vec3::Y * floor.stage.hover;
            boss.pos = boss.home;
            w.step([Input::default(); 2]);
            w.level.floor_mut().sign = None;
        }
        let high = last.map_or(w.level.floor_mut().boss.as_ref().unwrap().home, |l| l.1) + Vec3::Y * 4.0;
        let ground = high - Vec3::Y * w.level.ground_below(high).unwrap().dist;
        for (i, p) in w.players.iter_mut().flatten().enumerate() {
            p.pos = ground + Vec3::new(0.0, RADIUS, i as f32 * 1.5);
            (p.prev_pos, p.safe) = (p.pos, p.pos);
        }
        w
    }

    /// `most`번 칠 때까지 등롱 밑으로 가서 뛴다. 둘이면 `turns`의 사람이 차례로 치고, 나머지는 비켜 선다.
    fn play(w: &mut World, most: u32, turns: [usize; 2]) -> Sign {
        let solo = w.solo();
        for _ in 0..60 * 25 {
            let sign = w.level.floor.as_ref().unwrap().sign.clone();
            let inputs = std::array::from_fn(|i| {
                let (Some(s), Some(p)) = (&sign, &w.players[i]) else { return Input::default() };
                let mine = s.hits < most && turns[s.hits as usize % 2] == i;
                let to = (s.pos - p.pos).with_y(0.0) + if !solo && !mine { Vec3::Z * 2.5 } else { Vec3::ZERO };
                let camera = &w.cameras[i];
                let stick = glam::Vec2::new(to.dot(camera.right()), to.dot(camera.heading)).clamp_length_max(1.0);
                Input { stick, jump: mine && s.pos.y - p.pos.y < 3.6 && to.length() < 1.0 && w.tick % 12 < 8, ..Input::default() }
            });
            w.step(inputs);
            if w.level.floor.as_ref().unwrap().signed {
                return w.level.floor.as_ref().unwrap().sign.clone().unwrap();
            }
        }
        panic!("등롱이 박히지 않는다");
    }

    #[test]
    fn sign_falls_within_reach_after_every_boss() {
        for place in [Place::Roof, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple] {
            // 아무것도 안 해도 박히고 가장 작은 상을 준다.
            let mut w = won(place, 1);
            w.step([Input::default(); 2]);
            assert!(w.level.floor.as_ref().unwrap().sign.is_some() && w.finished.is_none(), "{place:?}");
            let purse = w.party.purse;
            assert_eq!(play(&mut w, 0, [0; 2]).hits, 0);
            assert_eq!(w.party.purse, purse + 5, "{place:?}");
            // 네 번 치면 성장 점수를 받고, 같은 층에서 또 받지는 않는다.
            let mut w = won(place, 1);
            let sign = play(&mut w, 4, [0; 2]);
            assert_eq!((sign.hits, w.heroes[0].points, w.heroes[1].points), (4, 1, 1), "{place:?}");
            assert_eq!((sign.prize, w.prize(4)), (Prize::Point, Prize::Coins(12)));
            // 혼자 여섯 번을 이어 치면 이어 친 몫을 다섯 냥 다 받는다.
            let mut w = won(place, 1);
            let purse = w.party.purse;
            let sign = play(&mut w, 6, [0; 2]);
            assert_eq!((sign.hits, sign.prize, w.party.purse), (6, Prize::Coins(18), purse + 18 + 5), "{place:?}");
        }
    }

    /// 뛰면서 이겨도 사람 옆에 떨어지고, 출구에 서 있어도 상을 읽은 뒤에 층이 끝난다.
    #[test]
    fn sign_lands_beside_a_jumper_and_the_prize_is_read_first() {
        for place in [Place::Roof, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple] {
            let mut w = won(place, 1);
            let p = w.players[0].as_mut().unwrap();
            p.pos += Vec3::new(-6.0, 1.5, 0.0);
            let at = p.pos;
            w.step([Input::default(); 2]);
            let sign = w.level.floor.as_ref().unwrap().sign.clone().unwrap();
            assert!((sign.pos - at).with_y(0.0).length() < 3.1, "{place:?} {} {at}", sign.pos);

            let mut w = won(place, 1);
            let end = w.level.floor_mut().stage.gate.unwrap_or(w.level.at(w.level.length() - 1.0));
            let p = w.players[0].as_mut().unwrap();
            p.pos = end + Vec3::Y * RADIUS;
            (p.prev_pos, p.safe) = (p.pos, p.pos);
            let mut landed = None;
            while w.finished.is_none() {
                // 옛 성은 출구에 서는 대신 두레박을 타야 끝난다.
                w.step([if place == Place::Keep { w.bot(0) } else { Input::default() }, Input::default()]);
                landed = landed.or(w.level.floor.as_ref().unwrap().signed.then_some(w.tick));
                assert!(w.tick < 60 * 30, "{place:?}");
            }
            assert!(w.tick - landed.unwrap() >= 150, "{place:?}");
        }
    }

    /// 마지막 순간에 쳐도 친 것이면 튀어 오른다.
    #[test]
    fn every_hit_pops_the_sign() {
        for jump in 150..230 {
            let mut w = won(Place::Roof, 1);
            w.step([Input::default(); 2]);
            let under = w.level.floor.as_ref().unwrap().sign.as_ref().unwrap();
            let spot = under.pos.with_y(under.foot + RADIUS);
            w.players[0].as_mut().unwrap().pos = spot;
            for t in 0..260 {
                w.step([Input { jump: (jump..jump + 8).contains(&t), ..Input::default() }, Input::default()]);
                let floor = w.level.floor.as_ref().unwrap();
                assert!(!floor.signed || floor.sign.as_ref().is_none_or(|s| s.hits == 0 || s.ticks - s.hit_at > 10), "{jump}");
            }
        }
    }

    #[test]
    fn taking_turns_pays_more_and_time_runs_out() {
        let mut w = won(Place::Roof, 2);
        let purse = w.party.purse;
        assert_eq!(play(&mut w, 3, [0, 1]).hits, 3);
        assert_eq!(w.party.purse, purse + 10 + 2);
        // 둘인데 한 사람만 치면 더 받지 않는다.
        let mut w = won(Place::Roof, 2);
        let purse = w.party.purse;
        assert_eq!(play(&mut w, 3, [0; 2]).hits, 3);
        assert_eq!(w.party.purse, purse + 10);
        let mut w = won(Place::Roof, 1);
        assert!(play(&mut w, u32::MAX, [0; 2]).ticks < LIMIT + 200);
    }

    /// 박히기 전에 끄면 한 번 더 떨어지고, 박힌 뒤에는 다시 떨어지지 않는다. 받은 점수를 써도 파일은 읽힌다.
    #[test]
    fn saving_keeps_the_prize_exactly_once() {
        let mut w = won(Place::Roof, 1);
        // 레벨이 준 점수를 모두 쓴 것보다 하나 더 쓸 수 있다.
        w.heroes[0].stats[0] = 2;
        let load = |w: &World| {
            let mut again = World::new(Level::of(Place::Roof));
            let text = serde_json::to_string(&w.save()).unwrap();
            assert!(again.restore(&serde_json::from_str(&text).unwrap()));
            again
        };
        w.step([Input::default(); 2]);
        assert!(!load(&w).level.floor.unwrap().signed);
        play(&mut w, 4, [0; 2]);
        assert!(w.heroes[0].raise(crate::rpg::Stat::Power));
        assert!(load(&w).level.floor.unwrap().signed);
    }
}
