//! 성의 심장을 끝까지 푸는 자동 입력과, 방마다 다음에 할 일.

use glam::{Vec2, Vec3};

use super::layout::*;
use crate::castle::{Blade, Floor, Mover, sees_enemy, walk};
use crate::level::Look;
use crate::rooms::Bot;
use crate::rpg::{BOULDER, Element, FLAME, GUST, TIDE};
use crate::{Input, RADIUS, World};

/// 할 일 줄에 적을 다음 목표. 보스 무대에서는 없다.
pub(crate) fn goal(w: &World) -> Option<&'static str> {
    let on = |group| w.level.group_on(group, w.tick);
    let high = |y: f32| w.players.iter().flatten().any(|p| p.pos.y > y);
    let east = |x: f32| w.players.iter().flatten().any(|p| p.pos.x > x);
    Some(match w.room()? {
        0 if on(YARD) => "테라스 끝 쇠문 너머로",
        0 if high(TERRACE - 1.0) => "테라스의 종을 치자",
        0 if east(COURT + 46.0) => "탑 조각을 밟고 테라스로",
        0 => "먹구름을 걷고 동쪽으로",
        1 if on(LAMPS) => "홀 북쪽의 문으로",
        1 => "세 팔 끝의 종을 모두 치자",
        2 => "대시로 커튼을 뚫고 꼭대기로",
        3 if east(super::drum::WEST) => "두 닻을 함께 밟아 방을 굴리자",
        3 if high(EAVES - 6.0) => "발코니 밑을 지나 동쪽으로",
        3 => "첨탑 밑을 지나 서쪽 문으로",
        4 if on(MEET) => "북쪽의 문으로",
        4 if w.solo() => "빗장을 풀고 북쪽 두 발판을 밟자",
        4 => "갈라져서 서로 빗장을 풀어 주자",
        5 if east(OLD + 100.0) => "막 너머로 서로 문을 열어 주자",
        5 if east(OLD + 73.0) => "두 탑의 발판을 함께 밟자",
        5 => "기억의 방들을 지나 동쪽으로",
        6 => "폭풍의 눈을 돌아 내려가자",
        7 => "무너지는 길을 달려 동쪽 끝으로",
        _ => return None,
    })
}

/// `x`의 벽에 난 문이 `goal`과의 사이에 있으면 그 문을 똑바로 지난다.
fn through(p: Vec3, x: f32, z: f32, goal: Vec3) -> Vec3 {
    if (p.x > x) == (goal.x > x) {
        return goal;
    }
    let way = (goal.x - p.x).signum();
    if (p.z - z).abs() > 0.7 && (p.x - x).abs() < 4.0 { Vec3::new(x - way * 2.0, 0.0, z) } else { Vec3::new(x + way * 1.5, 0.0, z) }
}

/// 서 있는 곳에서 `goal`까지 뛰거나 날아 건넌다. `goal`은 내려설 자리의 윗면이다.
pub(super) fn leap(w: &World, i: usize, goal: Vec3) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let press = w.tick % 4 < 2;
    let to = (goal - p.pos).with_y(0.0);
    let feet = p.pos.y - RADIUS;
    let below = |ahead: f32| {
        let at = p.pos + to.normalize_or_zero() * ahead;
        w.level.ground_below(at).is_none_or(|g| g.dist > 3.0)
    };
    let hook = p.hook.is_none() && to.length() > 5.0 && w.pick_hook(p.pos, p.facing).is_some();
    let climb = goal.y > feet + 0.2 && to.length() < 4.5;
    let (jump, special) = if p.ground.is_some() {
        let edge = below(0.6 + p.speed() * 0.08);
        ((edge || climb) && !hook, (edge || climb) && hook && press)
    } else {
        let short = goal.y > feet || to.length() > 2.0 && below(0.0);
        (p.vel.y > 0.0 || p.air_jump && short && press, hook && p.vel.y < 6.0 && press || i == 1 && p.vel.y < 0.0 && below(0.0))
    };
    // 선반 밑으로 들어가 머리를 부딪치지 않게 다 솟은 다음에 옮겨 간다.
    let under = p.ground.is_none() && goal.y > feet + 0.1 && to.length() < 4.0;
    let stick = if under { Vec2::ZERO } else { walk(w, i, goal) };
    Input { stick, jump, special, ..Default::default() }
}

/// `from`에 서서 `at` 쪽을 보는 스틱과, 다 돌아섰는지.
pub(super) fn line_up(w: &World, i: usize, from: Vec3, at: Vec3) -> (Vec2, bool) {
    let Some(p) = &w.players[i] else { return (Vec2::ZERO, false) };
    let to = (at - p.pos).with_y(0.0).normalize_or(Vec3::X);
    // 등지고 왔으면 더 가까이 가서 돌아선다.
    let near = (p.pos - from).with_y(0.0).length() < if p.facing.dot(to) > 0.0 { 1.0 } else { 0.5 };
    let aimed = near && p.facing.dot(to) > 0.97;
    let stick = if aimed { Vec2::ZERO } else { walk(w, i, if near { p.pos + to } else { from }) };
    (stick, aimed)
}

/// 맞는 대롱을 들고 `at`에 있는 막힌 것을 연다. 이미 열렸으면 `None`.
fn unseal(w: &World, i: usize, element: Element, at: Vec3, from: Vec3) -> Option<Input> {
    let p = w.players[i].as_ref()?;
    w.level.blocks.iter().find(|b| b.look == Look::Sealed(element) && b.half.y > 0.0 && b.center.distance(at) < 1.0)?;
    let (stick, aimed) = line_up(w, i, from, at);
    let weapon = match element {
        Element::Earth => BOULDER,
        Element::Wind => GUST,
        Element::Fire => FLAME,
        Element::Water => TIDE,
    };
    let ready = w.heroes[i].weapon == weapon;
    // 씨앗은 작아서 같은 높이까지 뛰어올라 쏜다.
    let level = element != Element::Water || (at.y - p.pos.y).abs() < 0.6;
    Some(Input {
        stick,
        jump: aimed && ready && if p.ground.is_some() { !level } else { p.vel.y > 0.0 },
        attack: aimed && ready && level || sees_enemy(w, i),
        swap: !ready && w.tick % 4 < 2,
        ..Default::default()
    })
}

pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    // 문은 둘을 함께 옮기므로 한 사람만 누른다. 온 길로 되돌아가지는 않는다.
    let room = floor.room(p.pos);
    let way_on = floor.passage(p.pos).is_some_and(|(n, side)| n == room && side == 0 && w.passable(&floor.passages[n]));
    if way_on && p.ground.is_some() && (i == 0 || w.solo()) {
        return Input { special: !p.held.special, ..Default::default() };
    }
    let b = Heart { b: Bot::new(w, i, p), floor };
    let input = match room {
        0 => b.court(),
        1 => b.hall(),
        2 => b.shaft(),
        3 => b.invert(),
        4 => b.ring(),
        5 => b.memory(),
        6 => b.eye(),
        7 => b.way(),
        _ => {
            let swap = w.heroes[i].weapon != FLAME && w.party.weapons.contains(&FLAME) && w.tick % 4 < 2;
            return match floor.stage.guide(p.pos) {
                Some(at) => crate::boss::travel(w, i, at),
                _ => Input { swap, ..b.shoot(Vec3::new(super::isles::EXIT + 1.5, 0.0, b.lane())) },
            };
        }
    };
    Input { dash: input.dash || b.veiled(), ..input }
}

struct Heart<'a> {
    b: Bot<'a>,
    floor: &'a Floor,
}

impl Heart<'_> {
    /// 둘이 서로 비켜서는 쪽.
    fn lane(&self) -> f32 {
        if self.b.i == 0 { -1.0 } else { 1.0 }
    }

    fn leap(&self, goal: Vec3) -> Input {
        leap(self.b.w, self.b.i, goal)
    }

    /// 거친 면 사이를 차고 오르다가, 턱에 가까우면 `out` 쪽으로 한 번 더 뛰어 올라선다.
    fn scale(&self, first: f32, top: f32, out: f32) -> Input {
        let p = self.b.p;
        // 턱에 못 미치는 박자에 갇히면 끝없이 같은 자리를 차므로, 이따금 내려서서 다시 시작한다.
        if p.ground.is_none() && self.b.w.tick % 600 < 60 {
            return Input::default();
        }
        if p.ground.is_some() || p.wall.is_some() || self.b.feet().y < top - 4.5 {
            return self.b.climb(first);
        }
        let camera = self.b.w.cameras[self.b.i];
        Input { stick: Vec2::new(camera.right().x, camera.heading.x) * out, jump: p.vel.y > 0.0 || p.air_jump && !p.held.jump, ..Default::default() }
    }

    fn unseal(&self, element: Element, at: Vec3, from: Vec3) -> Option<Input> {
        unseal(self.b.w, self.b.i, element, at, from)
    }

    /// 앞에 보이는 적을 쏘면서 `goal`로 간다.
    fn shoot(&self, goal: Vec3) -> Input {
        Input { attack: sees_enemy(self.b.w, self.b.i), ..self.b.walk(goal) }
    }

    /// `from`에 서서 `at`에 있는 종을 친다.
    fn ring_bell(&self, from: Vec3, at: Vec3) -> Input {
        let (stick, aimed) = line_up(self.b.w, self.b.i, from, at);
        let near = (self.b.feet() - from).with_y(0.0).length() < 1.4;
        Input { attack: aimed, ..if near { Input { stick, ..Default::default() } } else { self.b.go(from.x, from.y, from.z) } }
    }

    fn lit(&self, at: Vec3) -> bool {
        self.b.w.level.switches.iter().any(|s| s.pos.distance(at) < 0.1 && s.on_until > 0)
    }

    fn open(&self, group: usize) -> bool {
        self.b.w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0)
    }

    /// 바로 앞을 수정 커튼이 막고 있는지.
    fn veiled(&self) -> bool {
        let p = self.b.p;
        let ahead = |b: &crate::level::Block| b.look == Look::Crystal && b.half.y > 0.0 && (1..9).any(|n| b.push_out(p.pos + p.facing * n as f32 * 0.4, 0.3).is_some());
        self.b.w.tick % 4 < 2 && self.b.w.level.blocks.iter().any(ahead)
    }

    /// `x`에 놓인 톱니와 승강기.
    fn blade(&self, x: f32) -> &Blade {
        self.floor.blades.iter().find(|b| (b.from.x - x).abs() < 0.1).expect("톱니가 있다")
    }

    fn lift(&self, x: f32) -> &Mover {
        self.floor.movers.iter().find(|m| (m.from.x - x).abs() < 0.1).expect("승강기가 있다")
    }

    /// 씨앗 둘을 차례로 키워 밟고 `top`에 오른다.
    fn seeds(&self, [low, high]: [Vec3; 2], from: Vec3, top: Vec3) -> Input {
        let p = self.b.p;
        let feet = self.b.feet();
        let middle = Vec3::Y * 0.35;
        let on = |step: Vec3| (feet - step).with_y(0.0).abs().max_element() < 1.7 && feet.y > step.y - 0.2;
        if on(high) && p.ground.is_some() && (p.speed() > 1.0 || (feet - high).with_y(0.0).length() > 0.9) {
            return self.b.walk(high);
        }
        if on(high) || feet.y > high.y + 0.2 && (feet - low).dot(high - low) > 4.0 {
            return self.leap(top);
        }
        if on(low) {
            // 땅에서 뛰어온 것이면 한 번 내려선 다음에 다시 뛴다.
            if p.ground.is_none() && p.vel.y <= 0.0 && feet.y < high.y - 0.2 {
                return self.b.walk(low);
            }
            return self.unseal(Element::Water, high - middle, low).unwrap_or(self.leap(high));
        }
        // 발판 사이의 바닥에 떨어졌으면 옆으로 비켜 돌아 나온다.
        let way = (high - low).with_y(0.0).normalize();
        let past = (feet - low).dot(way);
        if p.ground.is_some() && feet.y < 0.3 && past > -1.9 {
            let aside = (feet - low).with_y(0.0) - way * past;
            let out = if aside.length() < 2.2 { aside.normalize_or(way.cross(Vec3::Y)) } else { -way };
            return self.b.walk(p.pos + out * 3.0);
        }
        if let Some(input) = self.unseal(Element::Water, low - middle, from) {
            return input;
        }
        if p.ground.is_some() && ((feet - low) - way * past).with_y(0.0).length() > 1.4 {
            return self.b.walk(from);
        }
        if past > 0.0 { self.leap(high) } else { self.b.go(low.x, low.y, low.z) }
    }

    fn court(&self) -> Input {
        let (feet, side) = (self.b.feet(), self.lane());
        let v = |x: f32, y: f32, z: f32| Vec3::new(COURT + x, y, z);
        let (x, y) = (feet.x - COURT, feet.y);
        let go = |x: f32, y: f32, z: f32| self.b.go(COURT + x, y, z);
        if y > TERRACE - 1.0 && x < 90.0 {
            return match x {
                62.0.. if !self.b.on(YARD) => self.ring_bell(v(70.0, TERRACE, -4.5 + side), v(66.0, TERRACE + 2.2, -7.0)),
                58.5.. => go(56.0, TERRACE + 1.0, -4.2 + side * 0.7),
                50.5.. => go(48.0, TERRACE, -4.5 + side),
                _ => self.unseal(Element::Fire, v(36.0, TERRACE + 2.25, -4.5), v(39.4, TERRACE, -4.5 + side)).unwrap_or(go(if x > 33.0 { 32.0 } else { 29.0 }, TERRACE, if x > 33.0 { -4.5 } else { -5.4 })),
            };
        }
        match x {
            ..22.0 => self.unseal(Element::Wind, v(22.0, 2.25, 0.0), v(17.0, 0.0, side)).unwrap_or(go(26.0, 0.0, side * 0.8)),
            ..35.5 => self.leap(v(37.8, 0.7, 2.0 + side)),
            ..40.0 if y > -1.0 => self.leap(v(43.2, 1.4, -2.0 + side)),
            ..47.0 => self.leap(v(50.0, 0.0, side)),
            _ if y > 8.0 => self.leap(v(86.6, TERRACE, -4.5 + side)),
            _ if y > 3.9 && x < 110.0 => self.leap(v(95.5, 8.4, -4.5 + side)),
            // 조각 밑에 있으면 남쪽으로 돌아 나온다.
            ..101.5 => go(104.0, 0.0, 2.0),
            _ if feet.z < 0.2 => self.leap(v(104.0, 4.2, -4.0 + side)),
            _ => self.leap(v(104.0 + side, 4.2, -3.0)),
        }
    }

    fn hall(&self) -> Input {
        let (feet, side, w, i) = (self.b.feet(), self.lane(), self.b.w, self.b.i);
        let v = |x: f32, y: f32, z: f32| Vec3::new(HALL + x, y, z);
        let (x, z) = (feet.x - HALL, feet.z);
        let go = |x: f32, y: f32, z: f32| self.b.go(HALL + x, y, z);
        // 문 옆의 벽에 걸리지 않게 문을 똑바로 지난다.
        let pass = |door: f32, x: f32| {
            let at = through(self.b.p.pos, HALL + door, 0.0, v(x, 0.0, side));
            self.b.go(at.x, 0.0, at.z)
        };
        let next = LAMP.iter().position(|&at| !self.lit(at));
        let hub = (50.0..74.0).contains(&x) && z > -10.5;
        // 등불을 켠 팔에서 가운데로 돌아온다.
        if !hub && z < -10.0 {
            return if next == Some(2) { self.water() } else { go(65.0 + side * 0.6, if z < -44.0 { CLIFF } else { 0.0 }, z + 8.0) };
        }
        if x < 50.0 && next != Some(0) {
            return if x > 37.5 { pass(46.0, 52.0) } else { self.leap(v(39.5, 0.0, side)) };
        }
        if x > 74.0 && next != Some(1) {
            return if x < 92.0 { pass(78.0, 72.0) } else { self.leap(v(89.5, 0.0, side)) };
        }
        match next {
            Some(0) => {
                if let Some(input) = self.unseal(Element::Wind, v(46.0, 2.25, 0.0), v(51.0, 0.0, side)) {
                    return input;
                }
                let lit = w.level.switches.iter().any(|s| s.group == RINGS && s.on_until > 0);
                if x < 14.5 {
                    let target = v(11.0, 2.2, -4.4);
                    return if !lit { self.ring_bell(v(11.0, 0.0, -0.6), target) } else { self.ring_bell(v(10.5, 0.0, side), LAMP[0]) };
                }
                if x > 44.5 {
                    return pass(46.0, 42.0);
                }
                if lit || i == 1 {
                    return self.leap(v(12.4, 0.0, side));
                }
                // 혼자면 이쪽 과녁을 쏘고, 둘이면 1P는 기다린다.
                let input = self.ring_bell(v(39.6, 0.0, -0.8), v(39.6, 3.6, -4.4));
                Input { attack: input.attack && w.solo(), ..input }
            }
            Some(1) => {
                if let Some(input) = self.unseal(Element::Fire, v(78.0, 2.25, 0.0), v(73.0, 0.0, side)) {
                    return input;
                }
                match x {
                    ..88.0 => pass(78.0, 89.5),
                    ..104.0 => self.leap(v(105.6, 0.0, side)),
                    _ => self.ring_bell(v(114.0, 0.0, side), LAMP[1]),
                }
            }
            Some(_) => go(62.0, 0.0, -13.0),
            None if z > -6.0 => go(53.5, 0.0, -7.0),
            None => go(53.5, 0.0, -7.4),
        }
    }

    /// 물의 팔: 씨앗으로 벼랑에 올라 끝의 등불까지.
    fn water(&self) -> Input {
        let (feet, side) = (self.b.feet(), self.lane());
        let v = |x: f32, y: f32, z: f32| Vec3::new(HALL + x, y, z);
        let z = feet.z;
        if feet.y > CLIFF - 0.3 && z < -31.5 {
            return match z {
                -43.0.. => self.b.go(HALL + 62.0 + side, CLIFF, -45.0),
                -49.4.. => self.leap(v(62.0 + side, if z > -44.4 { CLIFF + 0.8 } else { CLIFF }, if z > -44.4 { -47.4 } else { -52.0 })),
                _ => self.ring_bell(v(62.0 + side, CLIFF, -55.0), LAMP[2]),
            };
        }
        self.seeds([v(61.0, 1.35, -26.4), v(61.0, 3.55, -29.4)], v(61.0 + side * 0.8, 0.0, -22.4), v(61.0, CLIFF, -33.0))
    }

    fn shaft(&self) -> Input {
        let p = self.b.p;
        let feet = self.b.feet();
        let (x, y) = (feet.x - SHAFT, feet.y);
        let z = self.b.lane * 0.8;
        let v = |x: f32, y: f32| Vec3::new(SHAFT + x, y, z);
        let go = |x: f32, y: f32| self.b.go(SHAFT + x, y, z);
        // 밑에 있는 고리를 잡지 않고 두 번 뛴다.
        let bare = |goal: Vec3| Input { special: false, ..self.leap(goal) };
        let gone = p.ground.is_none();
        let floor = ((y + 0.3) / 12.0).floor() * 12.0;
        match y {
            47.7.. if x > 8.4 => match x {
                ..57.0 => go(60.0, 48.0),
                _ => go(60.0, 48.0),
            },
            35.7.. => match x {
                ..8.6 => if gone || x < 6.8 { self.scale(1.0, 48.0, 1.0) } else { go(6.3, 36.0) },
                ..32.6 => go(6.3, 36.0),
                // 가운데 섬을 날아 넘으면 다음 섬에 못 미치므로 먼저 내려선다.
                ..50.0 if !gone || x < 43.0 => bare(v(30.0, 36.0)),
                67.6.. if gone => self.scale(-1.0, 36.0, -1.0),
                _ => bare(v(45.0, 36.0)),
            },
            23.7.. => match x {
                ..8.4 if gone => self.scale(1.0, 24.0, 1.0),
                ..51.4 => self.leap(v(54.0, 24.0)),
                67.4.. if gone || x > 69.2 => self.scale(1.0, 36.0, -1.0),
                _ => go(69.8, 24.0),
            },
            11.7.. => match x {
                ..8.6 => if gone || x < 6.8 { self.scale(1.0, 24.0, 1.0) } else { go(6.3, 12.0) },
                ..30.6 => go(6.3, 12.0),
                67.6.. if gone => self.scale(-1.0, 12.0, -1.0),
                43.6.. => go(42.8, 12.0),
                _ => bare(v(28.4, 12.0)),
            },
            _ if x > 67.4 && (gone || x > 69.2) => self.scale(1.0, 12.0, -1.0),
            _ => go(69.8, floor.max(0.0)),
        }
    }

    fn invert(&self) -> Input {
        let (feet, side) = (self.b.feet(), self.lane());
        let v = |x: f32, y: f32, z: f32| Vec3::new(INVERT + x, y, z);
        let (x, y) = (feet.x - INVERT, feet.y);
        let go = |x: f32, y: f32| self.b.go(INVERT + x, y, side);
        if x > 136.8 {
            return self.drum();
        }
        if y > 14.0 {
            // 골에 빠졌으면 앞의 턱으로 뛰어오른다.
            let sunk = y < EAVES - 1.0 && self.b.p.ground.is_some();
            return match x {
                _ if sunk => self.leap(v([17.5, 33.5, 60.0, 86.0].into_iter().find(|&e| e > x).unwrap_or(86.0) + 1.5, EAVES, side)),
                ..38.0 => go(39.0, EAVES),
                ..60.4 => self.leap(v(62.0, EAVES, side)),
                ..72.0 => go(73.0, EAVES),
                ..86.4 => self.leap(v(88.0, EAVES, side)),
                ..100.0 if !self.open(WINDOW) => self.ring_bell(v(94.0, EAVES, side), v(103.0, EAVES + 4.4, 0.0)),
                _ => go(x + 6.0, EAVES),
            };
        }
        match x {
            // 문을 지날 때는 문설주에 걸리지 않게 가운데로 간다.
            90.5.. => go(if x > 95.0 { x - 4.0 } else { 89.0 }, 0.0),
            74.5.. => self.leap(v(72.4, 0.0, side)),
            10.0.. => go(x - 4.0, 0.0),
            _ => self.b.go(INVERT + 6.0, 0.0, -3.2),
        }
    }

    /// 구르는 방: 둘이면 하나씩, 혼자면 차례로 닻을 밟는다. 다 굴리면 아래쪽 문으로 나간다.
    fn drum(&self) -> Input {
        let drum = self.floor.drum.as_ref().expect("구르는 방이 있다");
        if drum.turned == super::drum::TURNS && drum.ticks == 0 {
            let at = through(self.b.p.pos, super::drum::WEST - 0.7, 0.0, Vec3::new(INVERT + 130.0, 0.0, self.lane()));
            return self.b.go(at.x, 0.0, at.z);
        }
        let Some(spots) = drum.anchors() else { return Input::default() };
        let held = |at: Vec3| self.b.w.level.switches.iter().any(|s| s.pos.distance(at) < 0.1 && s.on_until > self.b.w.tick + 60);
        let mine = if self.b.w.solo() { usize::from(held(spots[0])) } else { self.b.i };
        let (mut goal, feet) = (spots[mine], self.b.feet());
        // 높은 옷장에는 안쪽에 붙은 디딤돌로 오른다. 옷장 뒤에 있으면 비어 있는 가운데로 돌아 나온다.
        if goal.y > feet.y + 2.5 {
            let middle = super::drum::WEST + super::drum::LONG / 2.0;
            if self.b.p.ground.is_some() && feet.z.abs() > 3.0 {
                return self.b.walk(Vec3::new(middle, 0.0, if (feet.x - middle).abs() > 1.5 { feet.z.signum() * 10.0 } else { 0.0 }));
            }
            goal += Vec3::new((middle - goal.x).signum() * 4.3, 1.9 - goal.y, 0.0);
        }
        if feet.distance(goal) < 0.8 { self.b.walk(goal) } else { self.leap(goal) }
    }

    /// 고리의 길을 따라 (`x`, `z`)로 간다. `x`는 서쪽 길이면 6, 동쪽 길이면 62쯤이다.
    fn along(&self, x: f32, z: f32) -> Input {
        let feet = self.b.feet();
        let (here, at) = (feet.x - RING, feet.z);
        let go = |x: f32, z: f32| self.b.go(RING + x, 0.0, z);
        if (here - x).abs() < 4.0 {
            return go(x, z);
        }
        // 다른 쪽 길에 있으면 가까운 복도를 지나 건너간다.
        let hall = 28.0 * at.signum();
        if at.abs() > 24.5 { go(x, hall) } else { go(here, hall) }
    }

    fn ring(&self) -> Input {
        let (b, w, side) = (&self.b, self.b.w, self.lane());
        let feet = b.feet();
        let (x, z) = (feet.x - RING, feet.z);
        if b.on(MEET) {
            return self.along_north(34.0, -30.4);
        }
        if z < -23.0 {
            // 둘이면 하나씩, 혼자면 동쪽을 밟고 서쪽으로 달린다.
            let pressed = |x: f32| w.level.switches.iter().any(|s| s.pos.distance(Vec3::new(RING + x, 0.0, -28.0)) < 0.1 && s.on_until >= w.tick);
            let target = if w.solo() { if pressed(43.0) { 25.0 } else { 43.0 } } else if b.i == 0 { 25.0 } else { 43.0 };
            return self.along_north(target, -28.0);
        }
        let gate = |n: usize, west: bool| self.open(if west { WEST[n] } else { EAST[n] });
        let west = if w.solo() { x < 34.0 && gate(0, true) && gate(1, true) } else { b.i == 0 };
        // 건너편 빗장을 여는 발판을 밟고 나서, 이쪽 빗장이 열리면 지난다.
        let column = if west { 6.0 } else { 62.0 };
        if w.solo() {
            return match () {
                _ if !gate(0, false) => self.along(6.0, 15.0),
                _ if z > -9.0 && !gate(1, false) => self.along(62.0, -8.0),
                _ if x > 50.0 || !gate(1, true) => self.along(62.0, -28.0),
                _ => self.along(6.0, -28.0),
            };
        }
        match () {
            _ if !gate(0, !west) => self.along(column, 15.0),
            _ if !gate(0, west) => self.along(column, 13.0),
            _ if !gate(1, !west) => self.along(column, -3.0),
            _ if !gate(1, west) => self.along(column, -5.0),
            _ => self.along(column + side * 0.5, -28.0),
        }
    }

    fn along_north(&self, x: f32, z: f32) -> Input {
        self.b.go(RING + x, 0.0, z)
    }

    fn memory(&self) -> Input {
        let (feet, side, w, i) = (self.b.feet(), self.lane(), self.b.w, self.b.i);
        let p = self.b.p;
        let at = p.pos - Vec3::X * OLD;
        let v = |x: f32, y: f32, z: f32| Vec3::new(OLD + x, y, z);
        let clear = |b: &Blade, p: Vec3| (0..30).step_by(5).all(|soon| b.at(w.tick + soon).distance(p) > b.radius + 1.2);
        let old = 3.0;
        match at.x {
            ..28.0 if at.x < 25.4 => self.leap(v(26.4, 0.0, side)),
            ..36.6 => if feet.y > 7.0 && at.x > 31.0 { self.b.go(OLD + 39.0, 0.0, side) } else { self.leap(v(old + 30.0, 7.6, side)) },
            ..47.0 => self.b.walk(through(p.pos, OLD + 47.0, 0.0, v(50.0, 0.0, side))),
            ..57.0 if feet.y < DAM - 0.1 => {
                let lift = &w.level.blocks[self.lift(OLD + 54.8).block];
                let top = lift.center + Vec3::Y * 0.35;
                if (p.pos - top).with_y(0.0).abs().max_element() < 1.6 && feet.y > top.y - 0.3 {
                    if top.y > 5.2 || p.ground.is_none() { self.leap(v(57.7, DAM, 0.6)) } else { self.shoot(top) }
                } else if feet.y > 1.0 {
                    self.leap(v(57.7, DAM, 0.6))
                } else if at.x < 49.0 && !clear(self.blade(OLD + 50.6), v(50.6, 0.5, at.z)) {
                    self.shoot(v(48.4, 0.0, side * 0.8))
                } else if top.y < 0.9 {
                    self.leap(top)
                } else {
                    self.shoot(v(52.3, 0.0, 0.6 + side))
                }
            }
            // 탑 위에서 한 번 서야 다시 두 번 뛸 수 있다.
            ..59.0 if p.ground.is_none() => self.leap(v(58.0, DAM, 0.6)),
            ..68.5 => {
                let waiting = feet.y > DAM - 0.1 && at.x < 58.2 && p.ground.is_some();
                if waiting && !clear(self.blade(OLD + 59.0), v(59.0, DAM + 0.5, at.z)) { self.shoot(v(57.6, 0.0, 0.6)) } else { self.leap(v(69.5, 0.0, side)) }
            }
            ..73.0 => self.unseal(Element::Fire, v(73.0, 2.25, 0.0), v(69.6, 0.0, side)).unwrap_or(self.shoot(through(p.pos, OLD + 73.0, 0.0, v(76.0, 0.0, side)))),
            ..100.0 if !self.open(TOWERS) => self.towers(),
            ..100.5 => self.shoot(through(p.pos, OLD + 100.0, 0.0, v(103.0, 0.0, side))),
            ..118.8 => lanes(w, i, self.open(SOUTH), self.open(NORTH)),
            _ => self.b.go(OLD + 125.0, 0.0, -3.8),
        }
    }

    /// 두 탑을 오르는 자동 입력.
    fn towers(&self) -> Input {
        let (w, i, p, floor) = (self.b.w, self.b.i, self.b.p, self.floor);
        let v = |x: f32, y: f32, z: f32| Vec3::new(OLD + x, y, z);
        let (at, feet, press) = (p.pos, p.pos.y - RADIUS, w.tick % 4 < 2);
        let go = |goal: Vec3| Input { stick: walk(w, i, goal), attack: sees_enemy(w, i), ..Default::default() };
        if i == 1 && !w.solo() {
            let wind = floor.winds.iter().find(|w| w.group == Some(LIFT)).expect("바람이 있다");
            let top = v(94.0, HIGH_TOWER, -5.0);
            if feet > HIGH_TOWER - 0.1 && at.x > OLD + 91.5 {
                return go(top);
            }
            let rising = floor.lifts(at) && p.ground.is_none();
            let goal = if feet > HIGH_TOWER + 1.5 || p.ground.is_none() && feet > HIGH_TOWER && !floor.lifts(at) { top } else { wind.pos };
            let ready = wind.on && goal.distance(at.with_y(0.0)) < 1.2;
            return Input { jump: ready || rising, special: p.ground.is_none(), ..go(goal) };
        }
        let plate = w.level.switches.iter().find(|s| s.group == TOWERS).expect("발판이 있다");
        let pressed = plate.on_until >= w.tick;
        // 혼자면 탑의 발판을 밟고 10초 안에 바닥의 발판까지 달려간다.
        if w.solo() && pressed {
            return Input { attack: false, ..go(v(96.5, 0.0, 3.4)) };
        }
        let c = &w.level.crates[0];
        let lift = v(77.0, 0.0, 3.6);
        if !w.solo() && feet < 1.0 && !(c.pos.distance(lift) < 1.5 && !c.held) {
            if c.held {
                let goal = at + (lift - at).with_y(0.0).normalize_or_zero() * 2.0;
                let aimed = p.facing.dot((goal - at).normalize_or_zero()) > 0.95;
                return Input { special: press && aimed, ..go(goal) };
            }
            return Input { special: press && c.pos.distance(at) < 1.8, ..go(c.pos) };
        }
        if feet > LOW_TOWER - 0.1 {
            return Input { jump: p.vel.y > 0.0, ..go(v(80.0, 0.0, -5.0)) };
        }
        let top = w.level.blocks[floor.sprouts[0].block].center + Vec3::Y * 0.35;
        let on = (at - top).with_y(0.0).abs().max_element() < 1.4 && feet > top.y - 0.4;
        if on || feet > 2.0 {
            // 다 자란 새싹에서 탑으로 뛴다.
            return if top.y > 4.8 && feet > 4.0 { leap(w, i, v(79.4, LOW_TOWER, -5.0)) } else { Input { attack: true, ..go(top) } };
        }
        if top.y < 0.8 { leap(w, i, top) } else { go(v(76.2, 0.0, -1.6)) }
    }

    fn eye(&self) -> Input {
        let feet = self.b.feet();
        let (x, z) = (feet.x - EYE, feet.z + 26.0);
        let side = match () {
            _ if z >= 40.0 && x < 40.0 => 0,
            _ if x >= 40.0 && z > 12.0 => 1,
            _ if z <= 12.0 && x > 12.0 => 2,
            _ => 3,
        };
        // 같은 변을 두 바퀴째 지나는지는 높이로 안다.
        let turn = if feet.y > ledge(side) - CATCH - 1.0 { side } else { side + 4 };
        let s = [x, 52.0 - z, 52.0 - x, z][side];
        let w = self.b.lane * 1.2;
        if turn == TURNS {
            return self.b.go(EYE + 6.0, 0.0, if z < 16.0 { -9.0 } else { -8.6 });
        }
        let to = |s: f32| round(turn, s, w, ledge(turn));
        let go = |s: f32| {
            let at = to(s);
            self.b.go(at.x, at.y, at.z)
        };
        match (turn, s) {
            (1, ..20.0) => go(23.0),
            (1, ..32.0) => go(35.0),
            (2, ..30.0) => self.leap(to(32.0)),
            (4, ..34.0) => self.leap(to(36.0)),
            (5, ..31.0) => self.leap(to(33.0)),
            _ => go(46.0),
        }
    }

    fn way(&self) -> Input {
        let p = self.b.p;
        let (feet, side) = (self.b.feet(), self.lane());
        let v = |x: f32, y: f32, z: f32| Vec3::new(WAY + x, y, z);
        let (x, y) = (feet.x - WAY, feet.y);
        let go = |x: f32, y: f32| self.b.go(WAY + x, y, side);
        match x {
            ..68.0 => go(70.0, 0.0),
            ..82.5 => self.leap(v(84.0, 0.0, side)),
            ..108.0 => go(110.0, 0.0),
            ..183.5 => self.b.ride([WAY + 110.0, WAY + 126.0], v(112.0, 0.0, 0.0), [WAY + 126.0, WAY + 184.0], 0.0),
            ..206.0 => Input { jump: p.ride.is_some() || self.b.hop(false), ..go(x + 5.0, 0.0) },
            ..216.6 => self.leap(v(218.4, ISLE, 0.0)),
            ..220.0 => self.b.walk(v(224.0, ISLE, 0.0)),
            ..230.4 => self.leap(v(232.0, 0.0, 0.0)),
            ..247.0 if y < 5.0 => go(249.6, 0.0),
            ..252.0 if y < RUIN - 0.2 => if p.ground.is_none() || x > 249.0 { self.scale(1.0, RUIN, 1.0) } else { go(249.8, 0.0) },
            ..253.0 => Input { jump: self.b.hop(false), ..self.b.walk(v(256.0, 0.0, 0.0)) },
            ..264.5 if y > 5.0 => go(273.0, RUIN - 2.5),
            ..276.0 if y > 5.0 => go(284.0, RUIN - 5.5),
            ..287.0 if y > 3.0 => go(295.0, RUIN - 9.0),
            ..313.0 => go(x + 5.0, 0.0),
            ..316.0 => self.sealed(316.0, Element::Fire),
            ..338.0 => if x > 333.0 { self.sealed(338.0, Element::Wind) } else { go(x + 5.0, 0.0) },
            ..350.0 => go(351.0, 0.0),
            ..380.5 => self.leap(v(382.0, 0.0, side)),
            ..424.0 => go(x + 6.0, 0.0),
            _ => self.b.go(WAY + 426.4, 0.0, 0.0),
        }
    }

    fn sealed(&self, x: f32, element: Element) -> Input {
        let v = |x: f32, y: f32, z: f32| Vec3::new(WAY + x, y, z);
        self.unseal(element, v(x, 2.25, 0.0), v(x - 4.5, 0.0, self.lane())).unwrap_or(self.b.walk(through(self.b.p.pos, WAY + x, 0.0, v(x + 4.0, 0.0, self.lane()))))
    }
}

/// 막으로 나뉜 길을 지나는 자동 입력.
fn lanes(w: &World, i: usize, south: bool, north: bool) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let v = |x: f32, y: f32, z: f32| Vec3::new(OLD + x, y, z);
    let (at, feet) = (p.pos, p.pos.y - RADIUS);
    let go = |goal: Vec3| Input { stick: walk(w, i, goal), attack: sees_enemy(w, i), ..Default::default() };
    let alone = w.solo();
    // 북쪽 길: 먹구름을 걷고 씨앗을 키워 선반의 발판을 밟는다.
    if !south {
        if i == 1 && !alone {
            return go(v(105.5, 0.0, 3.0));
        }
        let door = v(108.0, 2.25, -3.5);
        // 막 남쪽에 있으면 서쪽 끝을 돌아 온다.
        if at.x < OLD + 109.0 && at.z > -1.0 {
            return go(v(102.6, 0.0, if at.x > OLD + 103.4 { at.z } else { -3.5 }));
        }
        if let Some(input) = unseal(w, i, Element::Wind, door, v(104.6, 0.0, -3.5)) {
            return input;
        }
        if at.x < OLD + 109.0 {
            return go(through(at, OLD + 108.0, -3.5, v(110.0, 0.0, -3.0)));
        }
        let (low, high) = (v(111.0, 1.35, -2.4), v(114.2, 3.55, -2.4));
        let middle = Vec3::Y * 0.35;
        if let Some(input) = unseal(w, i, Element::Water, low - middle, v(109.2, 0.0, -2.4)) {
            return input;
        }
        // 바닥에 떨어졌으면 발판을 북쪽으로 돌아 나와 다시 오른다.
        if p.ground.is_some() && feet < 0.3 && at.x > OLD + 109.6 {
            return go(v(if at.z < -4.4 { 109.0 } else { at.x - OLD }, 0.0, -5.2));
        }
        let on = |top: Vec3| (at - top).with_y(0.0).abs().max_element() < 1.7 && feet > top.y - 0.2;
        if feet > SHELF - 0.2 {
            return Input { jump: p.vel.y > 0.0, ..go(v(114.6, 0.0, -5.8)) };
        }
        if on(high) && p.ground.is_some() && (p.speed() > 1.0 || (at - high).with_y(0.0).length() > 0.9) {
            return go(high);
        }
        if on(high) || feet > 3.7 && at.x > OLD + 113.0 {
            return leap(w, i, v(114.6, SHELF, -5.4));
        }
        if on(low) {
            return unseal(w, i, Element::Water, high - middle, low).unwrap_or(leap(w, i, high));
        }
        return leap(w, i, if at.x > OLD + 112.6 { high } else { low });
    }
    // 남쪽 길: 발판을 밟아 북쪽 문을 열고 쇠문을 치운다.
    if i == 1 && !alone || alone && !north {
        // 북쪽 길에 있으면 막을 돌아 나온다.
        if at.x < OLD + 104.6 && at.z < 1.5 {
            return go(v(102.8, 0.0, 3.0));
        }
        // 낮은 씨앗 발판을 선반 밑으로 비켜 간다.
        if at.z < 0.0 && at.x > OLD + 109.6 {
            return go(v(if at.z > -4.7 { at.x - OLD } else { 109.0 }, 0.0, -5.3));
        }
        if at.z < 0.0 && at.x > OLD + 108.6 && (at.z + 3.5).abs() > 0.7 {
            return go(v(109.0, 0.0, -3.5));
        }
        if at.z < 0.0 {
            return go(through(at, OLD + 108.0, -3.5, v(103.0, 0.0, -3.5)));
        }
        if at.x < OLD + 109.0 {
            return go(through(at, OLD + 108.0, 3.0, v(110.5, 0.0, 3.0)));
        }
        if !north {
            return go(v(113.5, 0.0, 3.6));
        }
    }
    if at.z > 0.0 && at.x > OLD + 104.0 {
        let iron = v(118.0, 2.25, 3.0);
        // 문 앞에 싸 둔 적이 있으면 가운데에서는 막히므로 비켜 선다.
        return unseal(w, i, Element::Fire, iron, v(114.6, 0.0, 2.1)).unwrap_or(go(through(at, OLD + 118.0, 3.0, v(120.0, 0.0, 3.0))));
    }
    if at.x < OLD + 104.0 && at.z > -2.0 {
        return go(v(102.6, 0.0, -3.5));
    }
    // 낮은 씨앗 발판이 길을 막으므로 선반 밑으로 지난다.
    if at.x > OLD + 108.6 && at.x < OLD + 115.8 && feet < 1.0 {
        return go(v(if at.z > -4.7 { at.x - OLD } else { 116.4 }, 0.0, -5.3));
    }
    if !north {
        return go(v(116.4, 0.0, -3.5));
    }
    go(through(at, OLD + 108.0, -3.5, through(at, OLD + 118.0, -3.5, v(120.0, 0.0, -3.0))))
}
