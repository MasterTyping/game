//! 한 사람이 온실의 모든 것을 얻는지 보는 시험.

use glam::{Quat, Vec3};

use super::floor::{CURTAIN, FALLS, GLASS, MOON, RAIN, ROSE, SPANS, UNDER, WIND, YARD, reach, ride, shoot};
use super::glass;
use crate::castle::Place;
use crate::level::{Level, Look};
use crate::rooms::Bot;
use crate::rpg::Element;
use crate::solo::{Route, everything};
use crate::{Input, RADIUS, World};

/// 끝까지 간 사람이 깨운 눈과 종.
const LIT: &[usize] = &[69, 47, 48, 58, 80, 135, 113, 146, 124, 157, 102, 14, 25, 91, 153];

const fn at(room: usize, x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(SPANS[room][0] + x, y, z)
}

const fn route(name: &'static str, from: Vec3, ticks: u32, play: fn(&World, usize, u32) -> Input) -> Route {
    Route { name, from, needs: &[], wand: None, lit: LIT, play, ticks }
}

fn go(w: &World, i: usize, goal: Vec3) -> Input {
    reach(&Bot::new(w, i, w.players[i].as_ref().unwrap()), goal)
}

/// 두 자리 사이에 남은 가장 가까운 동전으로 간다.
fn nearest(w: &World, i: usize, low: Vec3, high: Vec3) -> Option<Input> {
    let far = |c: &Vec3| c.distance(w.players[i].as_ref().unwrap().pos);
    let coins = w.level.floor.as_ref()?.coins.iter().filter(|c| c.cmpge(low).all() && c.cmple(high).all());
    coins.min_by(|a, b| far(a).total_cmp(&far(b))).map(|&c| go(w, i, c - Vec3::Y * 0.8))
}

/// 두 자리 사이의 동전을 모두 줍고 선다.
fn gather(w: &World, i: usize, low: Vec3, high: Vec3) -> Input {
    nearest(w, i, low, high).unwrap_or_default()
}

/// 상자를 들어 유리 상자 안의 발판에 던지고, 불어 오른 바람을 타고 선반으로 간다.
fn throw_and_ride(w: &World, i: usize, _: u32) -> Input {
    let p = w.players[i].as_ref().unwrap();
    let b = Bot::new(w, i, p);
    let (thing, plate, wind) = (&w.level.crates[0], at(YARD, 43.0, 0.0, -6.0), at(YARD, 43.5, 0.0, 1.5));
    if b.on(WIND) {
        // 바람은 선 채로 떠오른다.
        return if p.pos.y > 11.5 || p.ground.is_some() && p.pos.y > 10.0 { gather(w, i, at(YARD, 48.0, 10.0, -7.0), at(YARD, 54.0, 11.0, -5.0)) } else { b.walk(wind) };
    }
    if !thing.held {
        // 던진 것이 날아가는 동안에는 다시 잡지 않는다.
        let near = thing.vel.length() < 1.0 && (thing.pos - p.pos).with_y(0.0).length() < 1.2;
        return Input { special: near && !p.held.special, ..b.walk(thing.pos) };
    }
    let turned = p.facing.dot((plate - p.pos).with_y(0.0).normalize()) > 0.95;
    Input { special: turned && !p.held.special, ..b.walk(plate) }
}

/// 끊긴 데를 힘껏 뛰어넘다가 남은 동전 앞에서 한 번 더 뛴다.
fn over_gap(w: &World, i: usize, [west, east]: [f32; 2]) -> Input {
    let p = w.players[i].as_ref().unwrap();
    let coin = w.level.floor.as_ref().unwrap().coins.iter().find(|c| c.cmpge(at(RAIN, west, 0.0, -10.0)).all() && c.cmple(at(RAIN, east, 40.0, 10.0)).all());
    let input = w.bot(i);
    coin.filter(|c| p.ground.is_none() && p.pos.x > at(RAIN, west, 0.0, 0.0).x && c.x - p.pos.x < 3.0).map_or(input, |c| Input { jump: !p.held.jump || p.vel.y > 0.0, ..Bot::new(w, i, p).walk(*c + (*c - p.pos).with_y(0.0).normalize_or_zero() * 3.0) })
}

const ROUTES: &[Route] = &[
    route("숨은 발판", at(YARD, 6.14, 0.0, -1.24), 700, |w, i, _| {
        let b = Bot::new(w, i, w.players[i].as_ref().unwrap());
        if w.level.blocks.iter().any(|b| b.look == Look::Ghost) {
            shoot(&b, at(YARD, 4.0, 0.0, -6.2), Vec3::X)
        } else if b.p.stood < 1.0 {
            reach(&b, at(YARD, 7.7, 1.4, -6.2))
        } else {
            gather(w, i, at(YARD, 1.0, 7.0, -7.0), at(YARD, 6.0, 8.0, -6.0))
        }
    }),
    route("상자와 바람", at(YARD, 41.7, 0.0, -3.08), 900, throw_and_ride),
    route("마당의 못 1", at(YARD, 3.0, 0.0, -1.5), 400, |w, i, _| gather(w, i, at(YARD, 0.0, -3.0, 10.0), at(YARD, 20.0, 0.0, 18.0))),
    route("마당의 못 2", at(YARD, 41.7, 0.0, -3.08), 400, |w, i, _| gather(w, i, at(YARD, 40.0, -3.0, 10.0), at(YARD, 52.0, 0.0, 18.0))),
    route("마당의 못 3", at(YARD, 82.75, 0.0, -0.58), 400, |w, i, _| gather(w, i, at(YARD, 80.0, -3.0, 10.0), at(YARD, 92.0, 0.0, 18.0))),
    route("숨은 상점", at(YARD, 38.73, 0.0, -2.7), 500, |w, i, _| nearest(w, i, at(YARD, 30.0, 0.0, -5.0), at(YARD, 36.0, 2.0, 3.0)).unwrap_or_else(|| shoot(&Bot::new(w, i, w.players[i].as_ref().unwrap()), at(YARD, 33.0, 0.0, -2.0), Vec3::NEG_Z))),
    route("종 밑", at(YARD, 82.16, 12.0, -4.05), 400, |w, i, _| gather(w, i, at(YARD, 74.0, 0.0, -5.0), at(YARD, 79.0, 10.0, 0.0))),
    route("폭포의 첫 이정표", at(FALLS, 14.9, 30.0, -75.4), 120, |w, i, _| go(w, i, at(FALLS, 11.0, 30.0, -74.6))),
    route("폭포의 선반 1", at(FALLS, 17.71, 30.0, -67.4), 400, |w, i, _| gather(w, i, at(FALLS, 0.0, 30.0, -62.0), at(FALLS, 4.0, 32.0, -58.0))),
    route("폭포의 선반 2", at(FALLS, 14.12, 24.0, -40.59), 400, |w, i, _| gather(w, i, at(FALLS, 24.0, 24.0, -34.0), at(FALLS, 28.0, 26.0, -30.0))),
    route("물미끄럼 1", at(FALLS, 13.84, 16.0, 15.44), 400, |w, i, _| gather(w, i, at(FALLS, 5.0, 13.0, 23.0), at(FALLS, 9.0, 16.0, 30.0))),
    route("물미끄럼 2", at(FALLS, 13.93, 15.04, 22.5), 400, |w, i, _| gather(w, i, at(FALLS, 20.0, 7.0, 37.0), at(FALLS, 25.0, 10.0, 44.0))),
    route("물미끄럼 3", at(FALLS, 13.98, 10.09, 34.86), 400, |w, i, _| gather(w, i, at(FALLS, 5.0, 2.0, 49.0), at(FALLS, 9.0, 6.0, 56.0))),
    route("수련 연못의 선반", at(FALLS, 14.93, 0.0, 65.0), 700, |w, i, _| if w.players[i].as_ref().unwrap().pos.x < at(FALLS, 3.2, 0.0, 0.0).x { gather(w, i, at(FALLS, 0.0, 7.0, 64.0), at(FALLS, 3.0, 9.0, 71.0)) } else { ride(&Bot::new(w, i, w.players[i].as_ref().unwrap()), 1, at(FALLS, 1.2, 7.0, 67.0)) }),
    route("회랑의 이정표", at(CURTAIN, 63.53, 0.0, -5.19), 160, |w, i, _| go(w, i, at(CURTAIN, 54.5, 0.0, 2.0))),
    route("회랑의 북쪽 선반", at(CURTAIN, 63.53, 0.0, -5.19), 500, |w, i, _| gather(w, i, at(CURTAIN, 57.0, 3.0, -13.0), at(CURTAIN, 73.0, 4.0, -11.0))),
    route("회랑의 남쪽 선반", at(CURTAIN, 109.45, 0.0, -6.92), 700, |w, i, t| if t < 100 { go(w, i, at(CURTAIN, 105.5, 0.0, 2.0)) } else { gather(w, i, at(CURTAIN, 108.0, 3.0, 11.0), at(CURTAIN, 124.0, 4.0, 13.0)) }),
    // 탑보다 먼저 와도 짝의 불 스킬로 연다.
    route("쇠문 뒤", at(CURTAIN, 119.35, 0.0, -6.85), 600, |w, i, t| {
        let b = Bot::new(w, i, w.players[i].as_ref().unwrap());
        let door = b.p.pos.x > at(CURTAIN, 131.8, 0.0, 0.0).x;
        if door { Input { pick: Some(Element::Fire), other: t % 80 == 60, jump: t % 40 < 3, ..b.walk(at(CURTAIN, 144.0, 0.0, 0.0)) } } else { w.bot(i) }
    }),
    route("위층의 이정표 1", at(CURTAIN, 131.42, 12.0, 0.0), 200, |w, i, _| go(w, i, at(CURTAIN, 127.5, 12.0, 2.0))),
    route("위층의 고리 구슬", at(CURTAIN, 61.17, 19.2, 0.0), 400, |w, i, t| go(w, i, if t < 200 { at(CURTAIN, 55.0, 12.0, 2.0) } else { at(CURTAIN, 52.0, 12.0, 0.0) })),
    route("갈고리 선반", at(CURTAIN, 43.57, 12.0, 0.0), 500, |w, i, t| {
        let hung = w.players[i].as_ref().unwrap().hook.is_some();
        Input { special: t % 20 == 10 && !hung, ..gather(w, i, at(CURTAIN, 33.0, 21.0, -1.0), at(CURTAIN, 39.0, 23.0, 1.0)) }
    }),
    route("위층의 서쪽 이정표", at(CURTAIN, 10.64, 12.0, 0.0), 200, |w, i, _| go(w, i, at(CURTAIN, 14.0, 12.0, 2.0))),
    route("동쪽 갱", at(GLASS, 18.68, 0.0, -0.49), 960, |w, i, t| {
        let p = w.players[i].as_ref().unwrap();
        let (b, y, x) = (Bot::new(w, i, p), p.pos.y, glass::spot(1, 15.8, 0.0, 0.0));
        match t {
            ..250 => reach(&b, at(GLASS, 43.5, 0.0, 0.0)),
            _ if y < 3.5 && p.ground.is_some() && (p.pos.x - x.x).abs() > 1.2 => reach(&b, x),
            _ if y < 3.5 => b.climb(1.0),
            _ if y > 16.5 && p.pos.x > at(GLASS, 38.0, 0.0, 0.0).x => reach(&b, at(GLASS, 43.5, 17.0, -3.4)),
            _ => w.bot(i),
        }
    }),
    route("달의 동전", at(MOON, 16.67, 0.0, -0.72), 1500, |w, i, _| gather(w, i, at(MOON, 0.0, 0.0, -20.0), at(MOON, 56.0, 2.0, 20.0))),
    route("갱의 이정표", at(UNDER, 5.9, 48.0, -0.4), 120, |w, i, _| go(w, i, at(UNDER, 3.0, 48.0, 2.0))),
    route("셋째 유리", at(UNDER, 22.1, 22.51, 0.0), 300, |w, i, _| gather(w, i, at(UNDER, 15.0, 24.0, -1.0), at(UNDER, 20.0, 25.0, 1.0))),
    route("넷째 유리", at(UNDER, 31.46, 12.45, 0.0), 600, |w, i, _| gather(w, i, at(UNDER, 17.0, 10.0, -1.0), at(UNDER, 34.0, 16.0, 1.0))),
    route("고래", at(UNDER, 9.77, -9.0, 0.0), 2400, |w, i, _| {
        let p = w.players[i].as_ref().unwrap();
        let near = w.level.floor.as_ref().unwrap().coins.iter().any(|c| (c.x - p.pos.x).abs() < 1.5 && (c.y - p.pos.y).abs() < 4.0);
        let input = w.bot(i);
        if near { Input { jump: Bot::new(w, i, p).hop(true), ..input } } else { input }
    }),
    route("물길의 이정표 1", at(RAIN, 8.4, 26.0, -4.4), 200, |w, i, _| go(w, i, at(RAIN, 4.0, 26.0, 3.0))),
    route("물길의 이정표 2", at(RAIN, 89.6, 21.5, 0.24), 200, |w, i, _| go(w, i, at(RAIN, 85.0, 21.5, -3.4))),
    route("물길의 공", at(RAIN, 8.4, 26.0, -4.4), 1500, |w, i, _| {
        let coin = w.players[i].as_ref().filter(|p| p.pos.x > at(RAIN, 62.0, 0.0, 0.0).x).and_then(|_| nearest(w, i, at(RAIN, 67.0, 20.0, 0.0), at(RAIN, 71.0, 30.0, 10.0)));
        coin.unwrap_or_else(|| w.bot(i))
    }),
    route("물길의 틈 1", at(RAIN, 118.47, 17.44, 7.38), 400, |w, i, _| over_gap(w, i, [130.0, 140.0])),
    route("물길의 틈 2", at(RAIN, 151.86, 10.79, -8.24), 400, |w, i, _| over_gap(w, i, [168.0, 178.0])),
    route("장미 1", at(ROSE, 21.36, 7.2, -4.93), 400, |w, i, _| gather(w, i, at(ROSE, 20.0, 9.0, -12.0), at(ROSE, 30.0, 10.0, 0.0))),
    route("장미 2", at(ROSE, 38.71, 14.4, 1.93), 400, |w, i, _| gather(w, i, at(ROSE, 30.0, 16.0, 5.0), at(ROSE, 42.0, 18.0, 12.0))),
    route("장미 3", at(ROSE, 56.54, 21.6, 0.83), 400, |w, i, _| gather(w, i, at(ROSE, 54.0, 23.0, -10.0), at(ROSE, 66.0, 25.0, 0.0))),
];

#[test]
fn one_player_unlocks_everything() {
    everything(Place::Crystal, 0, ROUTES);
}

/// 혼자면 1P도 앞마당의 바람에 떠오르지만, 상자를 발판에 올리기 전에는 불지 않는다. 짝이 오면 다시 새만 오른다.
#[test]
fn the_yard_wind_lifts_a_lone_hero_only_after_the_crate() {
    for (who, crate_on, high) in [(&[0][..], false, false), (&[0], true, true), (&[0, 1], true, false)] {
        let mut w = World::new(Level::of(Place::Crystal));
        who.iter().for_each(|&i| w.join(i));
        w.level.enemies.clear();
        if crate_on {
            w.level.crates[0].pos = at(YARD, 43.0, 0.7, -6.0);
        }
        let wind = at(YARD, 43.5, 0.0, 1.5);
        w.players[0].as_mut().unwrap().seat(wind + Vec3::Y * RADIUS, Vec3::X);
        let mut top = 0.0f32;
        for t in 0..60 * 12 {
            // 바람 자리를 맴돌며 두 번씩 뛴다.
            let goal = wind + Quat::from_rotation_y(t as f32 * 0.03) * Vec3::X * 1.2;
            let input = Input { jump: t % 60 < 20 || (24..40).contains(&(t % 60)), ..Bot::new(&w, 0, w.players[0].as_ref().unwrap()).walk(goal) };
            w.step([input, Input::IDLE]);
            top = top.max(w.players[0].as_ref().unwrap().pos.y);
        }
        assert!(w.level.group_on(WIND, w.tick) == crate_on && (top > 11.0) == high && (high || top < 7.0), "{who:?} {crate_on} {top}");
    }
}
