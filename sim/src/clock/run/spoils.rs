//! 한 사람이 태엽 탑의 모든 것을 얻는지 본다. 완주하는 자동 입력이 지나치는 것은 짧은 길로 얻는다.

use super::*;
use crate::castle::Place;
use crate::level::Look;
use crate::rpg::{GUST, TIDE};
use crate::solo::{Route, everything};

fn run(w: &World, i: usize) -> Run<'_> {
    let (p, floor) = (w.players[i].as_ref().unwrap(), w.level.floor.as_ref().unwrap());
    let (b, room) = (Bot::new(w, i, p), floor.room(p.pos));
    Run { floor, room, x: p.pos.x - SPANS[room][0], y: b.feet().y, z: p.pos.z, air: p.ground.is_none(), b }
}

impl Run<'_> {
    /// 서쪽 끝에서 잰 두 자리 사이에 남은 동전 가운데 `side`에 맞고 가장 가까운 것.
    fn coin(&self, [west, east]: [f32; 2], side: fn(Vec3) -> bool) -> Option<Vec3> {
        let here = |c: &&Vec3| (west..east).contains(&(c.x - SPANS[self.room][0])) && side(**c);
        self.floor.coins.iter().filter(here).copied().min_by(|a, b| a.distance(self.p().pos).total_cmp(&b.distance(self.p().pos)))
    }

    /// 머리 위의 동전은 밑에 가서 뛴다.
    fn snatch(&self, coin: Vec3) -> Input {
        let near = (coin - self.p().pos).with_y(0.0).length() < 1.4;
        let high = coin.y > self.p().pos.y + 0.9;
        Input { jump: self.b.hop(near && high) || self.again(near && high), ..self.b.walk(coin) }
    }

    /// 남은 동전을 가까운 것부터 줍는다. 다 주웠으면 선다.
    fn gather(&self, span: [f32; 2], side: fn(Vec3) -> bool) -> Input {
        self.coin(span, side).map_or(Input::default(), |c| {
            let foot = c - Vec3::Y * 0.9;
            if (c - self.p().pos).with_y(0.0).length() < 1.4 { self.snatch(c) } else { self.to(foot) }
        })
    }
}

const fn way(name: &'static str, from: Vec3, ticks: u32, play: fn(&World, usize, u32) -> Input) -> Route {
    Route { name, from, needs: &[], wand: None, lit: &[], play, ticks }
}

/// 우물의 벽감과 비탈과 꼭대기 단에 놓인 동전.
fn shelved(c: &Vec3) -> bool {
    let x = (c.x - at(SHAFT, MIDDLE, 0.0, 0.0).x).abs();
    x > 11.0 && c.y > 10.0 && c.y < 60.0 && c.x > at(SHAFT, 0.0, 0.0, 0.0).x && c.x < SPANS[SHAFT][1]
}

fn any(_: Vec3) -> bool {
    true
}

fn routes(lane: f32) -> Vec<Route> {
    let gate = |room: usize| at(room, 3.4, 0.0, 0.0);
    vec![
        way("앞마당의 더미", at(YARD, 3.4, 0.0, lane), 900, |w, i, _| {
            let r = run(w, i);
            match r.y {
                _ if r.coin([10.0, 14.0], any).is_some() => r.gather([10.0, 14.0], any),
                ..0.8 if r.x < 29.0 => r.to(r.at(27.5, 0.0, 13.0)),
                ..1.0 => r.to(r.at(31.5, 1.6, 13.0)),
                ..2.6 => r.to(r.at(35.5, 3.2, 16.5)),
                ..4.2 => r.to(r.at(39.5, 4.8, 13.5)),
                ..6.0 => r.to(r.at(43.6, 6.4, 16.5)),
                ..7.4 => r.to(r.at(49.0, TERRACE, 13.0)),
                _ => r.gather([48.0, 61.0], any),
            }
        }),
        way("더미 위", at(YARD, 3.4, 0.0, lane), 900, |w, i, _| {
            let r = run(w, i);
            // 서쪽 더미부터 하나씩 밟는다.
            let heap = r.floor.coins.iter().filter(|c| c.z > 10.0 && (r.at(31.0, 0.0, 0.0).x..r.at(40.0, 0.0, 0.0).x).contains(&c.x));
            match heap.min_by(|a, b| a.x.total_cmp(&b.x)) {
                Some(_) if r.y < 0.8 && r.x < 26.5 => r.to(r.at(27.5, 0.0, 13.0)),
                Some(c) => r.to(*c - Vec3::Y * 0.9),
                None => Input::default(),
            }
        }),
        way("앞마당의 계단", at(YARD, 3.4, 0.0, lane), 1500, |w, i, _| {
            let r = run(w, i);
            let low = r.coin([20.0, 28.0], any).is_some();
            let go = match r.coin(if low { [20.0, 28.0] } else { [30.0, 44.0] }, |c| c.z < 2.0) {
                Some(_) if low && r.x < 20.0 && r.floor.clock.court.fold < 1.0 => r.to(r.at(18.0, 0.0, court::LANE.0)),
                Some(c) => r.snatch(c),
                None => Input::default(),
            };
            Input { spell: low || r.x < 31.5 && !r.air, ..go }
        }),
        way("톱니 위", gate(HALL), 60 * 40, |w, i, _| {
            let r = run(w, i);
            let on = |p: Vec3| nave::aboard(p.with_y(0.5));
            let coin = r.floor.coins.iter().filter(|c| c.x < r.at(SHORES[1], 0.0, 0.0).x && c.x > r.at(0.0, 0.0, 0.0).x && on(**c) == on(r.p().pos)).min_by(|a, b| a.distance(r.p().pos).total_cmp(&b.distance(r.p().pos)));
            match coin.filter(|_| on(r.p().pos).is_some() && !r.air) {
                Some(c) => Input { spell: w.bot(i).spell, ..r.b.walk(*c) },
                None if r.x < SHORE_END + 2.0 => w.bot(i),
                None => Input::default(),
            }
        }),
        Route { wand: Some(GUST), ..way("구름 벽감", at(HALL, 61.0, 0.0, 2.0), 500, |w, i, t| {
            let r = run(w, i);
            let go = if t < 60 { r.b.walk(r.at(62.0, 0.0, -3.0)) } else { r.gather([60.0, 65.0], |c| c.z < -6.0) };
            Input { attack: t % 20 < 3, jump: false, ..go }
        }) },
        way("공과 도는 발판", at(HALL, 61.0, 0.0, 2.0), 60 * 60, |w, i, _| {
            let (r, bot) = (run(w, i), w.bot(i));
            let camp = r.at(154.5, 0.0, -4.0);
            let plates = r.floor.sets[r.floor.clock.nave.ferry].blocks.iter().map(|b| w.level.blocks[b.0].center);
            let near = plates.min_by(|a, b| a.distance(r.p().pos).total_cmp(&b.distance(r.p().pos))).unwrap();
            if r.p().ride.is_some() && r.x < 140.0 {
                // 갈 쪽의 동전이 있는 줄로 공을 튼다.
                return r.coin([r.x - 0.5, r.x + 17.0], any).map_or(bot, |c| Input { jump: bot.jump, ..r.b.walk(Vec3::new(r.p().pos.x + 6.0, 0.0, c.z * 1.25)) });
            }
            match r.coin([160.0, 176.0], any) {
                Some(_) if (151.0..161.0).contains(&r.x) && !r.air && r.floor.camp != Some(5) => r.to(camp),
                // 발판 위에 서서 동전 밑을 지날 때 뛴다.
                Some(c) if r.x > 161.0 => {
                    let over = (c - r.p().pos).with_y(0.0).length() < 1.2;
                    Input { jump: r.b.hop(over), ..r.b.walk(near) }
                }
                None if r.x > 178.0 && !r.air => Input::default(),
                _ => bot,
            }
        }),
        Route { wand: Some(TIDE), ..way("씨앗 선반", at(HALL, 184.9, 0.0, 2.0), 1200, |w, i, _| {
            let r = run(w, i);
            let grown = w.level.blocks.iter().any(|b| b.look == Look::Found && (b.center - r.at(177.3, 3.2, -3.3)).length() < 0.6);
            match r.y {
                _ if !grown => {
                    let (go, turned) = r.face(r.at(177.3, 3.2, -3.3));
                    let spot = r.at(182.0, 0.0, -3.3);
                    if !r.air && (r.p().pos - spot).with_y(0.0).length() > 0.8 { r.to(spot) } else { Input { attack: turned && r.y > 1.6, jump: r.b.hop(true), ..go } }
                }
                ..3.5 => r.to(r.at(177.3, 3.6, -3.3)),
                // 씨앗 위에서 곧게 두 번 뛴 다음 선반으로 든다.
                ..6.6 => Input { jump: r.b.hop(true) || r.again(true), ..r.b.walk(r.at(177.3, 3.6, -3.9)) },
                ..8.0 => Input { jump: r.b.hop(true) || r.again(true), ..r.b.walk(r.at(176.4, 8.1, -6.6)) },
                _ => r.gather([174.0, 180.0], |c| c.y > 8.0),
            }
        }) },
        way("골의 단", at(HALL, 187.3, 0.0, 1.6), 900, |w, i, _| run(w, i).gather([190.0, 200.0], |c| c.z > 12.0)),
        way("골의 바닥", at(HALL, 187.3, 0.0, 1.6), 600, |w, i, _| {
            let r = run(w, i);
            // 큰 톱날의 남쪽으로 돌아간다.
            match r.coin([204.0, 210.0], any) {
                Some(_) if r.x < 201.0 && r.z < 3.0 => r.b.walk(r.at(200.0, 0.0, 6.0)),
                Some(_) if r.x < 206.0 && r.z > 2.5 => r.b.walk(r.at(209.0, 0.0, 5.0)),
                Some(c) => r.b.walk(c),
                None => Input::default(),
            }
        }),
        way("우물의 바닥", gate(SHAFT), 900, |w, i, _| run(w, i).gather([44.0, 48.0], |c| c.y < 5.0)),
        way("우물", gate(SHAFT), 60 * 90, |w, i, _| {
            let r = run(w, i);
            // 접시가 단이나 비탈과 나란할 때 건너가 줍고 돌아온다.
            let coin = r.floor.coins.iter().filter(|c| shelved(c) && (c.y - 0.9 - r.y).abs() < if r.air || (r.x - MIDDLE).abs() < 7.5 { 2.0 } else { 4.0 } && (c.x - r.p().pos.x).abs() < 16.0).min_by(|a, b| a.distance(r.p().pos).total_cmp(&b.distance(r.p().pos)));
            let (pans, last) = (w.pans(), REST + TRAVEL - 0.2);
            if r.coin([40.0, 50.0], |c| c.y > 50.0).is_some() && pans[0] > last && r.p().hook.is_none() {
                // 동쪽 꼭대기 단은 동쪽 접시를 끝까지 올려 고리로 건넌다.
                let pan = r.at(PANS[1], pans[1], 0.0);
                return match r.p().stood {
                    _ if w.aboard(1, i) && pans[1] > last => r.sling(pan, w.level.hooks.iter().find(|h| h.pos.y > TOP && h.pos.x > r.at(MIDDLE, 0.0, 0.0).x).unwrap().pos, true),
                    _ if w.aboard(1, i) => w.bot(i),
                    _ if r.x > PANS[1] + 3.0 => r.gather([40.0, 50.0], |c| c.y > 50.0),
                    _ => r.to(pan),
                };
            }
            match coin {
                Some(c) if (c.x - r.p().pos.x).abs() < 1.2 => r.snatch(*c),
                Some(c) if (c.x - r.p().pos.x) * (r.x - MIDDLE) > 0.0 => Input { jump: r.b.hop((c.x - r.p().pos.x).abs() > 6.0), ..r.to(*c - Vec3::Y * 0.9) },
                _ => w.bot(i),
            }
        }),
        way("시침", gate(DIAL), 60 * 60, |w, i, _| {
            let (r, hour) = (run(w, i), dial::hour(w));
            match dial::aboard(w, i) {
                Some(1) => r.b.walk(dial::tip(1, hour)),
                // 두 발판이 나란할 때 멈춰 세우고 건너뛴다.
                Some(0) if HOPS.iter().any(|h| (h - hour).abs() < 0.03) || r.air => Input { spell: true, jump: r.b.hop(true) || r.again(true), ..r.b.walk(dial::tip(1, hour)) },
                Some(0) => r.b.walk(dial::tip(0, hour)),
                _ => w.bot(i),
            }
        }),
        way("승강기의 쉼터", at(PENDULUM, 14.0, 7.0, 1.9), 200, |w, i, _| run(w, i).gather([12.0, 14.0], any)),
        way("골 앞의 이정표", at(PENDULUM, 14.0, 7.0, 1.9), 900, |w, i, _| {
            let r = run(w, i);
            if r.y > 11.8 && r.x > 19.5 { r.to(r.at(22.0, 12.0, -4.0)) } else { w.bot(i) }
        }),
        way("골 너머", at(PENDULUM, 64.8, 12.0, 0.0), 900, |w, i, _| {
            let r = run(w, i);
            match r.coin([59.0, 63.0], any).or(r.coin([52.0, 54.0], any)) {
                Some(c) if c.y > 14.0 => r.to(r.at(46.8, 12.0, 0.0)),
                Some(_) => r.gather([59.0, 63.0], any),
                None => Input::default(),
            }
        }),
        way("단 밑의 이정표", at(PENDULUM, 64.8, 12.0, 0.0), 400, |w, i, _| run(w, i).b.walk(at(PENDULUM, 67.0, 0.0, -4.0))),
        way("추 앞의 이정표", at(PENDULUM, 95.3, 0.0, -0.2), 200, |w, i, _| run(w, i).to(at(PENDULUM, 91.5, 0.0, 3.0))),
        Route { lit: &[TOCK], ..way("조용한 벽", at(PENDULUM, 139.0, 0.0, 0.0), 900, |w, i, _| {
            let r = run(w, i);
            match r.coin([140.0, 149.0], any) {
                Some(_) => r.gather([140.0, 149.0], any),
                None if (r.p().pos - r.at(143.0, 0.5, -3.0)).length() > 0.8 => r.to(r.at(143.0, 0.0, -3.0)),
                None => {
                    let (go, turned) = r.face(r.at(143.0, 0.0, -5.8));
                    Input { attack: turned, ..go }
                }
            }
        }) },
        way("회랑의 앞", at(PENDULUM, 146.0, 0.0, 0.0), 500, |w, i, _| run(w, i).gather([151.0, 156.0], any)),
        way("회랑의 뒤", at(PENDULUM, 183.8, 0.0, 0.0), 500, |w, i, _| run(w, i).gather([179.0, 184.0], any)),
        way("통 밑의 북쪽 단", at(ORGEL, 3.4, tune::RIM.1, 0.0), 900, |w, i, _| run(w, i).gather([0.0, 40.0], |c| c.y < 3.0 && c.z < 0.0)),
        way("통 밑의 남쪽 단", at(ORGEL, 3.4, tune::RIM.1, 0.0), 900, |w, i, _| run(w, i).gather([0.0, 40.0], |c| c.y < 3.0 && c.z > 0.0)),
        way("벽의 단", at(ORGEL, 3.4, tune::RIM.1, 0.0), 60 * 90, |w, i, _| {
            let (r, tune) = (run(w, i), &w.level.floor.as_ref().unwrap().clock.tune);
            let left = |degrees, tooth| r.floor.coins.iter().any(|c| c.distance(tune::around(degrees, 18.0, tune::height(tooth) + 0.8)) < 2.0);
            for (degrees, tooth) in tune::LEDGES.into_iter().filter(|&(degrees, tooth)| left(degrees, tooth)) {
                let (top, a) = (tune::height(tooth), tune::angle(tooth, tune.turn));
                let out = (r.p().pos - r.at(tune::AXIS.x, r.p().pos.y, 0.0)).length();
                if (r.y - top).abs() > 0.6 || r.air && out < 12.0 { continue }
                let off = (a - degrees + 540.0).rem_euclid(360.0) - 180.0;
                let ledge = tune::around(degrees, 16.6, top);
                if out > 13.6 {
                    let c = r.floor.coins.iter().filter(|c| c.distance(ledge) < 5.0).min_by(|a, b| a.distance(r.p().pos).total_cmp(&b.distance(r.p().pos))).unwrap();
                    return r.b.walk(*c);
                }
                return r.b.walk(if off.abs() < 9.0 { ledge } else { tune::around(a, 11.0, top) });
            }
            w.bot(i)
        }),
        way("구덩이 위", at(BELT, 46.2, 0.0, 0.0), 300, |w, i, _| {
            let r = run(w, i);
            if r.coin([39.0, 40.0], any).is_some() { r.to(r.at(36.0, 0.0, 0.0)) } else { Input::default() }
        }),
        way("높은 단의 이정표", at(BELT, 94.9, HIGH, 0.0), 200, |w, i, _| run(w, i).to(at(BELT, 92.0, HIGH, 2.0))),
        way("제단의 동쪽", at(BELT, 103.7, HIGH, 0.0), 500, |w, i, _| {
            let r = run(w, i);
            if r.coin([106.0, 111.0], any).is_some() { r.gather([106.0, 111.0], any) } else { r.to(r.at(109.0, HIGH, 2.0)) }
        }),
        way("종탑의 서쪽 단", at(BELFRY, 11.5, 0.0, PLANE_Z), 60 * 60, |w, i, _| {
            let r = run(w, i);
            for (n, y) in belfry::LEDGES.into_iter().enumerate() {
                let Some(c) = r.coin([1.0, 4.0], if n == 0 { |c| c.y < 30.0 } else { |c| c.y > 30.0 }) else { continue };
                // 종이 서쪽 끝까지 오르면 건너간다.
                if r.y > y - 0.6 && r.y < y + 5.0 && r.x < 13.0 && (r.air || r.x < 5.2 || r.floor.clock.peal.swing < 0.02) {
                    return if r.x < 5.2 { r.b.walk(c) } else { r.to(r.at(3.2, y, PLANE_Z)) };
                }
            }
            w.bot(i)
        }),
        way("지붕", at(BELFRY, 48.3, 47.4, 0.0), 60 * 120, |w, i, _| {
            let r = run(w, i);
            let roof = SLOPES.iter().position(|s| r.x < s[2].0 + 3.0).unwrap_or(3);
            let here = [SLOPES[roof][0].0 - 1.0, SLOPES[roof][2].0.max(270.0 * f32::from(u8::from(roof == 3)))];
            if r.coin(here, any).is_some() { r.gather(here, any) } else if r.x < 270.0 { w.bot(i) } else { Input::default() }
        }),
    ]
}

#[test]
fn one_player_unlocks_everything() {
    everything(Place::Clock, 0, &routes(-1.5));
    everything(Place::Clock, 1, &routes(1.5));
}
