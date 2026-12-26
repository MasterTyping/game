//! 성의 심장을 끝까지 푸는 자동 입력과, 방마다 다음에 할 일.

use glam::{Vec2, Vec3};

use super::layout::*;
use super::{eye, slam, tumble, well};
use crate::castle::{Floor, sees_enemy, walk};
use crate::level::Look;
use crate::rooms::Bot;
use crate::rpg::{BOULDER, Element, FLAME, GUST, TIDE};
use crate::spell::Spell;
use crate::{Input, RADIUS, World};

/// 할 일 줄에 적을 다음 목표. 보스 무대에서는 없다.
pub(crate) fn goal(w: &World) -> Option<&'static str> {
    let on = |group| w.level.group_on(group, w.tick);
    let high = |y: f32| w.players.iter().flatten().any(|p| p.pos.y > y);
    let east = |x: f32| w.players.iter().flatten().any(|p| p.pos.x > x);
    Some(match w.room()? {
        0 if on(YARD) && high(TERRACE - 1.0) => "테라스 끝 쇠문 너머로",
        0 if on(YARD) => "들린 바닥을 타고 테라스로",
        0 if east(STUMP[0]) && w.solo() => "바닥 끝을 세게 밟아 방을 굴리자",
        0 if east(STUMP[0]) => "바닥을 내려찍고 덩굴로 방을 붙들자",
        0 if on(LIST) => "둑길을 올라 매달린 방으로",
        0 if east(COURT + 29.0) => "들린 다리 끝을 세게 밟아 쇠창살을 올리자",
        0 => "기운 돌판을 밟고 동쪽으로",
        1 if on(LAMPS) => "홀 북쪽의 문으로",
        1 if east(HALL + 88.0) && !w.level.floor.as_ref()?.heart.arms.lit(w, 1) => "기름과 불씨로 화덕을 돌리자",
        1 if !east(HALL + 44.0) && !w.level.floor.as_ref()?.heart.arms.lit(w, 0) => "찍은 쪽으로 굴려 금빛 문을 내리자",
        1 if w.players.iter().flatten().any(|p| p.pos.z < -12.0) && !w.level.floor.as_ref()?.heart.arms.lit(w, 2) => "그릇에 물을 부어 다리를 들자",
        1 => "세 팔 끝의 종을 모두 치자",
        2 if on(TUMBLE) => "방을 타고 꼭대기의 문으로",
        2 => "네 칸짜리 방을 굴리고 양쪽 톱니에 붙들자",
        3 if east(super::drum::WEST) => "두 닻을 함께 밟아 방을 굴리자",
        3 if high(EAVES - 6.0) => "뒤집힌 천장을 밟고 동쪽으로",
        3 => "첨탑 밑을 지나 서쪽 문으로",
        4 if on(MEET) => "북쪽의 문으로",
        4 => "둘로 갈라져 우물 건너에서 만나자",
        5 if on(super::model::ACROSS) => "북쪽의 문으로",
        5 if w.solo() => "제 무게로 모형 성을 기울여 가구를 비키자",
        5 => "한 사람은 탁자의 테를 밟아 짝이 걷는 모형 성을 기울이자",
        6 => match (0..eye::COUNT).find(|n| !on(EYES + n)).map(|n| eye::KINDS[n]) {
            Some(slam::Kind::Pour) => "트인 벽 쪽 바닥을 찍어 예배당을 쏟자",
            Some(slam::Kind::Heavy) if w.solo() => "바닥을 세게 밟아 예배당을 쏟자",
            Some(slam::Kind::Heavy) => "둘이 함께 찍어 무거운 예배당을 쏟자",
            Some(slam::Kind::Catch { both: true }) => "예배당을 양쪽으로 한 번씩 붙들자",
            Some(slam::Kind::Catch { .. }) => "구르는 예배당을 톱니에 붙들자",
            _ => "눈의 밑바닥 문으로",
        },
        7 if east(WAY + 390.0) => "고요한 길의 끝으로",
        7 if east(WAY + 303.0) || on(super::way::RELAY[1]) => "뒤집히는 본당을 달려 지나자",
        7 if east(WAY + 274.0) && !w.solo() => "둘이 함께 찍어 무거운 탑을 굴리자",
        7 if east(WAY + 236.0) && !east(WAY + 274.0) => "제멋대로 구르는 유리 등탑을 붙들자",
        7 if east(WAY + 190.0) => "별이 박힌 탑의 옆면을 찍어 굴리자",
        7 if east(WAY + 102.0) => "공을 타고 가시 둑길을 건너자",
        7 => "흔들리는 돌판을 밟고 문루를 지나자",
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
        // 누른 채로 내려섰으면 떼었다가 다시 누른다.
        ((edge || climb) && !hook && !p.held.jump, (edge || climb) && hook && press)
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
    let near = (p.pos - from).with_y(0.0).length() < if p.facing.dot(to) > 0.0 || p.vel.dot(to) > 0.0 { 1.0 } else { 0.5 };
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
        5 => b.model(),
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

pub(super) struct Heart<'a> {
    pub(super) b: Bot<'a>,
    pub(super) floor: &'a Floor,
}

impl Heart<'_> {
    /// 둘이 서로 비켜서는 쪽.
    pub(super) fn lane(&self) -> f32 {
        if self.b.i == 0 { -1.0 } else { 1.0 }
    }

    pub(super) fn leap(&self, goal: Vec3) -> Input {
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

    pub(super) fn unseal(&self, element: Element, at: Vec3, from: Vec3) -> Option<Input> {
        unseal(self.b.w, self.b.i, element, at, from)
    }

    /// 앞에 보이는 적을 쏘면서 `goal`로 간다.
    fn shoot(&self, goal: Vec3) -> Input {
        Input { attack: sees_enemy(self.b.w, self.b.i), ..self.b.walk(goal) }
    }

    /// `from`에 서서 `at`에 있는 종을 친다.
    pub(super) fn ring_bell(&self, from: Vec3, at: Vec3) -> Input {
        let (stick, aimed) = line_up(self.b.w, self.b.i, from, at);
        let near = (self.b.feet() - from).with_y(0.0).length() < 1.4;
        Input { attack: aimed, ..if near { Input { stick, ..Default::default() } } else { self.b.go(from.x, from.y, from.z) } }
    }

    pub(super) fn open(&self, group: usize) -> bool {
        self.b.w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0)
    }

    /// 바로 앞을 수정 커튼이 막고 있는지.
    fn veiled(&self) -> bool {
        let p = self.b.p;
        let ahead = |b: &crate::level::Block| b.look == Look::Crystal && b.half.y > 0.0 && (1..9).any(|n| b.push_out(p.pos + p.facing * n as f32 * 0.4, 0.3).is_some());
        self.b.w.tick % 4 < 2 && self.b.w.level.blocks.iter().any(ahead)
    }

    fn court(&self) -> Input {
        let (feet, side) = (self.b.feet(), self.lane());
        let v = |x: f32, y: f32, z: f32| Vec3::new(COURT + x, y, z);
        let (x, y) = (feet.x - COURT, feet.y);
        let go = |x: f32, y: f32, z: f32| self.b.go(COURT + x, y, z);
        // 윗길에서 테라스로 들어서서 쇠창살을 지난다.
        if y > TERRACE - 1.0 && x < 78.5 {
            return match x {
                // 쇠창살을 열지 않고 테라스에 뛰어올랐으면 도로 내려간다.
                ..68.0 if !self.b.on(YARD) => self.b.walk(v(x.max(63.0), 0.0, 4.0)),
                72.0.. => go(70.5, TERRACE, 3.4),
                68.0.. if feet.z > -1.0 => go(70.0, TERRACE, -4.5 + side),
                59.6.. => go(57.0, TERRACE + 0.7, -4.2 + side * 0.7),
                // 빠르게 건너왔으면 그대로 다음 틈에 빠지지 않게 조각 위에 내려선다.
                55.0.. if self.b.p.ground.is_none() && self.b.p.vel.y < 0.0 => self.b.walk(v(56.6, 0.0, -4.2)),
                50.6.. => go(48.0, TERRACE + 0.4, -4.5 + side),
                _ => self.unseal(Element::Fire, v(36.0, TERRACE + 2.25, -4.5), v(39.4, TERRACE, -4.5 + side)).unwrap_or(go(if x > 33.0 { 32.0 } else { 29.0 }, TERRACE, if x > 33.0 { -4.5 } else { -5.4 })),
            };
        }
        match x {
            ..70.2 => self.listing(),
            ..73.4 => go(74.2, BANK, 4.0 + side),
            _ => self.stump(x),
        }
    }

    /// 매달린 방을 굴려 서쪽이 들린 톱니에 걸고 비탈을 오른다. 둘이면 1P가 찍고 2P가 다리에서 덩굴을 던진다.
    fn stump(&self, x: f32) -> Input {
        let (p, w, side) = (self.b.p, self.b.w, self.lane());
        let c = &self.floor.heart.cradles[0];
        let z = self.b.feet().z;
        let inside = z < AXLE.z + slam::DEEP[1] + 0.2;
        let v = |x: f32, z: f32| Vec3::new(COURT + x, 0.0, z);
        let go = |x: f32, z: f32| self.b.go(COURT + x, self.b.feet().y, z);
        let open = c.caught() && c.westward();
        let flat = c.speed == 0.0 && !c.caught();
        if open {
            // 비탈의 끝에서 남쪽 윗길로 내려선다.
            return match (inside, x) {
                (true, ..79.8) => self.b.walk(v(76.5, 3.6)),
                (true, _) => self.b.walk(v(78.6, 0.2)),
                // 비탈이 다리와 만나는 데서 들어선다. 그 서쪽은 턱이 높다.
                (_, ..88.6) => go(90.0, 3.4),
                _ => self.b.walk(v(89.6, 0.0)),
            };
        }
        let slams = w.solo() || self.b.i == 0;
        if !slams {
            // 바닥이 어느 쪽으로 구르든 서쪽 끝이 들렸을 때 맨다.
            let ready = c.speed.abs() > 0.004 && c.westward() && (c.angle.rem_euclid(std::f32::consts::FRAC_PI_2) - std::f32::consts::FRAC_PI_3).abs() < 0.35;
            if inside {
                return go(90.0, 4.0);
            }
            let ring = c.rings().map(|n| w.level.anchors[n].pos).filter(|r| r.x < AXLE.x - 5.0).min_by(|a, b| a.y.total_cmp(&b.y)).expect("고리는 네 모서리에 있다");
            let (stick, aimed) = line_up(w, self.b.i, Vec3::new(COURT + 90.0, BANK, 4.2), ring);
            return Input { stick, ..self.b.cast(Spell::Vine, aimed && ready) };
        }
        if !inside {
            return if (84.0..98.0).contains(&x) { self.b.walk(v(x, -1.5)) } else { go(90.0, 3.4) };
        }
        // 동쪽 끝을 찍으면 서쪽이 먼저 들린다.
        let stand = x - 97.5;
        if !flat || stand.abs() > 1.0 {
            return if c.speed == 0.0 && c.caught() && !p.pounding { self.thump(true) } else { go(97.5, -1.0 + side * 0.5) };
        }
        let mate = w.players[1].as_ref().filter(|_| !w.solo());
        let waits = mate.is_some_and(|m| !m.active() || m.pos.x < COURT + 86.0 || m.pos.z < 1.0);
        self.thump(!waits)
    }

    /// 그 자리에서 뛰어 바닥을 찍는다. 2P는 두 번 뛰어 무게로 밟는다.
    pub(super) fn thump(&self, now: bool) -> Input {
        let p = self.b.p;
        let press = self.b.w.tick % 4 < 2;
        if p.ground.is_some() {
            return Input { jump: now && press, ..Default::default() };
        }
        if self.b.i == 0 { Input { jump: p.vel.y > 0.0, special: p.vel.y < 4.0 && press, ..Default::default() } } else { Input { jump: p.vel.y > 0.0 && p.air_jump || p.vel.y < 1.0 && p.air_jump && press || !p.air_jump && p.vel.y > 0.0, ..Default::default() } }
    }

    /// 뒤집히는 방: 아래 칸을 동쪽이 들리게 걸어 동쪽 윗길로, 위 칸을 서쪽이 들리게 걸어 서쪽 윗길로 오른 다음 굴뚝을 차고 오른다.
    fn shaft(&self) -> Input {
        let (p, w, side) = (self.b.p, self.b.w, self.lane());
        let feet = self.b.feet();
        let (x, y, z) = (feet.x - SHAFT, feet.y, feet.z);
        let v = |x: f32, y: f32, z: f32| Vec3::new(SHAFT + x, y, z);
        let go = |x: f32, y: f32, z: f32| self.b.go(SHAFT + x, y, z);
        let gone = p.ground.is_none();
        let c = self.floor.heart.cradle(TUMBLE);
        let inside = z < tumble::FACE - 0.1 && (tumble::AT - feet).with_z(0.0).length() < 23.0 && (17.0..58.5).contains(&x);
        if y > tumble::PEAK - 1.0 && x > 22.0 || y > tumble::PEAK - 0.05 && !gone {
            return go(66.0, tumble::PEAK, if x > 62.0 { -4.0 } else { side });
        }
        if y > tumble::NEST - 0.3 && x > 7.0 {
            return if x > 16.4 && y > 46.9 { self.leap(v(24.0, tumble::PEAK, side)) } else { self.leap(v(18.5, 47.0, side)) };
        }
        if y > tumble::WEST - 0.3 && x < 26.5 && !inside {
            return if x < 8.6 && (gone || x < 6.6) { self.scale(1.0, tumble::NEST + 1.4, 1.0) } else { go(6.0, tumble::WEST, if x > 15.0 { 3.4 } else { side }) };
        }
        if x > 56.0 && !inside {
            return match y {
                y if y > tumble::MIDDLE - 0.3 => go(54.0, tumble::MIDDLE, 3.0),
                y if y > 21.8 && (x > 69.4 || gone && y > 23.6 && x < 69.0) => self.leap(v(65.0, tumble::MIDDLE, side)),
                _ if x < 66.0 => go(68.0, tumble::EAST, 3.4),
                _ => self.leap(v(71.0, 22.0, side)),
            };
        }
        // 방 앞의 난간길이거나 방 속이다. 위에 있으면 서쪽을, 밑에 있으면 동쪽을 든다.
        let up = y > if inside && c.caught() { 22.5 } else { 22.0 };
        if y < tumble::LOW - 0.4 && !inside {
            return match x {
                ..13.0 if y < 2.4 => self.leap(v(11.5, 2.7, side)),
                ..14.0 => self.leap(v(16.0, 5.4, 3.4)),
                ..17.6 if y < 7.6 => self.leap(v(19.0, 8.0, 3.4)),
                _ => self.leap(v(23.0, tumble::LOW, 3.4)),
            };
        }
        let (rise, path) = (if up { -1.0 } else { 1.0 }, if up { tumble::MIDDLE } else { tumble::LOW });
        let at = tumble::AT;
        // 가라앉은 칸에서는 비탈을 거슬러 오르다가 난간길 높이에서 앞으로 나온다.
        let out = || if y > path - 3.0 || gone && z > 0.0 { self.leap(Vec3::new(feet.x, path, 3.4)) } else { self.b.walk(Vec3::new(feet.x + rise * 3.0, 0.0, -0.6)) };
        if c.caught() && c.westward() == up {
            // 들린 바닥의 끝까지 올라 앞의 윗길로 내려선다.
            let (foot, end) = if up { (3.0, 12.9) } else { (9.6, 20.4) };
            let off = (feet.x - at.x) * rise;
            return match inside {
                true if off > end - 1.2 => self.b.walk(at + Vec3::new(rise * (end - 0.6), 0.0, 4.6)),
                true if off > foot - 1.8 => self.b.walk(at + Vec3::new(rise * (off + 4.0), 0.0, 0.0)),
                // 가라앉은 칸에서는 비탈을 거슬러 난간길로 나온다.
                true => out(),
                // 들린 바닥이 난간길에서 가장 낮은 안쪽 끝에서 뛰어오른다.
                false if off < foot - 1.4 || off > foot + 1.0 && !gone => go(at.x - SHAFT + rise * (foot - 0.6), path, 2.6),
                false => self.leap(at + Vec3::new(rise * (foot + 0.2), if up { 2.0 } else { -12.4 }, 0.0)),
            };
        }
        let stand = v(if up { 46.0 } else { 28.5 }, path, 3.0);
        if !w.solo() && self.b.i == 1 && w.players[0].as_ref().is_some_and(|m| (m.pos.y - p.pos.y).abs() < 7.0) {
            // 2P는 난간길에서, 바라는 쪽이 들렸을 때 십자의 팔에 달린 고리를 맨다.
            if inside {
                return self.leap(Vec3::new(feet.x.clamp(SHAFT + 26.0, SHAFT + 49.0), path, 3.2));
            }
            let goal = if up { std::f32::consts::FRAC_PI_3 } else { std::f32::consts::FRAC_PI_6 };
            let ready = c.speed.abs() > 0.002 && c.westward() == up && (c.angle.rem_euclid(std::f32::consts::FRAC_PI_2) - goal).abs() < 0.32;
            let to = |r: &Vec3| (*r + Vec3::Y * 0.5 - p.pos).with_y(0.0).length();
            let ring = c.rings().map(|n| w.level.anchors[n].pos).filter(|r| (r.x - p.pos.x) * rise > 4.0 && r.y > path - 1.0 && (r.y - path) < 0.62 * to(r) && to(r) < 16.0).min_by(|a, b| to(a).total_cmp(&to(b)));
            let (stick, aimed) = line_up(w, self.b.i, stand, ring.unwrap_or(at.with_y(path)));
            return Input { stick, ..self.b.cast(Spell::Vine, aimed && ready && ring.is_some()) };
        }
        if inside && c.caught() {
            // 엉뚱한 톱니에 걸렸으면 기다리지 않고 그 자리를 찍는다.
            return if (feet.x - at.x) * rise < -1.0 { self.thump(true) } else { out() };
        }
        // 찍는 쪽의 반대쪽이 먼저 들린다.
        let spot = at.x - rise * tumble::STRIKE;
        let across = inside && (feet.x - at.x) * rise > -1.0;
        if !inside || y < path - 1.5 || across {
            return if across { self.b.walk(Vec3::new(feet.x, 0.0, 3.4)) } else if (feet.x - spot).abs() > 3.0 || !inside && c.speed != 0.0 { if inside { self.leap(Vec3::new(spot, path, 3.2)) } else { go(spot - SHAFT, path, 3.2) } } else { self.b.walk(Vec3::new(spot, 0.0, -1.0)) };
        }
        if (feet.x - spot).abs() > if gone { 2.0 } else { 1.0 } || (z + 1.0).abs() > 1.4 {
            return self.b.walk(Vec3::new(spot, 0.0, -1.0 + side * 0.4));
        }
        let mate = w.players[1].as_ref().filter(|m| self.b.i == 0 && m.active() && (m.pos.y - p.pos.y).abs() < 7.0);
        let waits = mate.is_some_and(|m| m.pos.z < tumble::FACE || (m.pos.x - stand.x).abs() > 3.0);
        self.thump(c.speed == 0.0 && !waits)
    }

    /// 구르는 방: 둘이면 하나씩, 혼자면 차례로 닻을 밟는다. 다 굴리면 아래쪽 문으로 나간다.
    pub(super) fn drum(&self) -> Input {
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
        // 윗문에서 떨어질 때는 날개를 펴지 않고 곧장 내려간다.
        if feet.distance(goal) < 0.8 || feet.y > goal.y + 4.0 { self.b.walk(goal) } else if (goal - feet).with_y(0.0).length() > 5.0 && feet.y < 1.0 { self.b.go(goal.x, goal.y, goal.z) } else { self.leap(goal) }
    }

    /// 저마다 제 쪽으로 반 바퀴를 돈다. 혼자면 서쪽으로 간다.
    fn ring(&self) -> Input {
        let off = self.b.feet() - well::MID;
        let side = if self.b.i == 0 || self.b.w.solo() { -1.0 } else { 1.0 };
        let turned = (off.x * side).atan2(off.z).to_degrees();
        // 온 길과 반대쪽으로 조금 넘어가 있어도 제 쪽으로 돌아온다.
        let turned = if turned < -90.0 { turned + 360.0 } else { turned };
        match turned {
            172.0.. => self.b.go(well::MID.x, well::LEVEL, -30.4),
            // 다리가 다 내려올 때까지 끝에 서 있는다.
            t if t > well::ARC[1] - 5.0 && t < well::ARC[2] && self.floor.heart.leaves.iter().any(|&n| self.floor.sets[n].value > 0.0) => Input::default(),
            t => self.b.walk(well::at(side, t.max(0.0) + 8.0, 28.0 + self.lane())),
        }
    }

    /// 눈의 둘레: 단마다 예배당에 들어 할 일을 하고, 쏟아지거나 문간의 바닥문으로 내려간다.
    fn eye(&self) -> Input {
        let (b, w, side) = (&self.b, self.b.w, self.lane());
        let (feet, p) = (b.feet(), b.p);
        let Some(n) = (0..eye::COUNT).find(|&n| feet.y > eye::step(n) - if n + 1 == eye::COUNT { 0.5 } else { eye::LID + 0.25 }) else {
            // 마지막 예배당이 쏟아지기 전에 밑바닥으로 떨어졌으면, 그 앞의 트인 데로 나와 문간으로 뛰어오른다.
            let clear = eye::porch(5)[1] + 1.6;
            return if b.on(EYES + eye::COUNT - 1) {
                b.go(EYE + 47.6, 0.0, -3.4)
            } else if feet.y < 0.2 && (feet.x < clear - 0.6 || feet.z < 3.6) {
                b.walk(Vec3::new(clear, 0.0, 5.0))
            } else {
                self.leap(Vec3::new(eye::well(5), eye::step(5), 5.0))
            };
        };
        let (at, y, way, done) = (eye::axle(n), eye::step(n), eye::side(n), b.on(EYES + n));
        let c = self.floor.heart.cradle(EYES + n);
        let off = feet - at;
        let go = |x: f32, z: f32| b.go(at.x + x, y, z);
        let inside = off.x.abs() < eye::DOORSTEP[0] && off.z < slam::DEEP[1] + 0.15 && feet.y < at.y + eye::HALF;
        let [near, far] = eye::porch(n);
        let porch = (near..=far).contains(&feet.x);
        // 예배당 너머의 허공에 내려섰으면 남쪽으로 돌아 문간으로 뛰어오른다.
        if feet.y < y - 1.0 && !inside && !porch {
            // 다리 끝 너머로 떨어졌으면 다리가 길을 막으므로 그 끝으로 뛰어오른다.
            return if !eye::pours(n) && off.x * way < -7.0 {
                self.leap(at.with_y(y) + Vec3::new(way * -6.2, 0.0, 5.0))
            } else if off.z < 3.0 && (off.x * way) < 0.0 { b.walk(Vec3::new(feet.x, 0.0, 5.0)) } else { self.leap(Vec3::new(eye::well(n), y, 5.0)) };
        }
        let well = Vec3::new(eye::well(n), y, -1.4);
        if eye::pours(n) {
            let hole = c.angle + c.open.unwrap_or(0) as f32 * std::f32::consts::FRAC_PI_2;
            if done {
                // 마지막 예배당은 뒤에 남은 사람도 문간 밑으로 내려서면 된다. 문턱에 선 사람은 돌아간 벽에 막히므로 남쪽으로 돌아 나간다.
                return if n + 1 == eye::COUNT && off.x.abs() > 5.9 && feet.y > y - 0.5 && off.z < 4.0 { b.walk(Vec3::new(eye::well(n), y, 5.4)) } else if inside { b.walk(at) } else if n + 1 == eye::COUNT { b.walk(Vec3::new(at.x, 0.0, 5.4)) } else if porch { b.walk(well) } else { go(way * 8.0, 4.0) };
            }
            if !inside {
                // 비탈에서 문간으로 올라서서, 트인 벽이 문간을 볼 때 든다.
                let facing = c.speed == 0.0 && hole.sin() * way > 0.9;
                return if porch && facing && (off.z + 1.0).abs() < 2.2 { b.go(at.x + way * 3.0, y, -1.0) } else { go(way * 8.4, if facing && porch { -1.0 + side * 0.6 } else { 4.0 }) };
            }
            let hit = if hole.sin().abs() > 0.5 { hole.sin().signum() } else { way };
            let heavy = c.kind == slam::Kind::Heavy;
            let slams = w.solo() || b.i == 0 || heavy;
            let spot = if slams { hit * 3.6 } else { hit * 1.0 };
            if (off.x - spot).abs() > if p.ground.is_some() { 0.8 } else { 1.4 } || (off.z + 1.0).abs() > 1.6 {
                return b.walk(at + Vec3::new(spot, 0.0, -1.0 + side * 0.5));
            }
            let mate = w.players[1 - b.i].as_ref().filter(|m| m.active());
            let waits = heavy && mate.is_some_and(|m| (m.pos.x - at.x).abs() > 5.0 || (m.pos.y - p.pos.y).abs() > 6.0);
            return if slams { self.thump(c.speed == 0.0 && !waits) } else { Input::default() };
        }
        // 톱니에 걸 예배당: 서쪽이 들린 톱니부터, 그다음은 동쪽이 들린 톱니
        let lit = |k: usize| c.lamps[k].is_none_or(|s| w.level.switches[s].on_until > 0);
        let want = if lit(0) { -1.0 } else { 1.0 };
        // 걸려 기운 바닥은 들린 쪽에서 다리로 내려서고, 꺼진 쪽으로 들어온다.
        let up = if c.speed == 0.0 && c.caught() { if c.westward() { -1.0 } else { 1.0 } } else { 0.0 };
        let leave = || if inside && off.x * up < 1.7 && up != 0.0 { b.walk(at + Vec3::new(up * 3.0, 0.0, -1.0)) } else { b.walk(Vec3::new(feet.x, 0.0, 5.0)) };
        if done {
            // 꺼진 귀퉁이의 다리 틈으로 내려간다.
            let low = eye::BREACH[0] * if c.westward() { 1.0 } else { -1.0 };
            return if inside { b.walk(at + Vec3::new(low, 0.0, 4.0)) } else if porch && feet.z < 4.0 { b.walk(Vec3::new(feet.x, 0.0, 5.0)) } else { b.walk(at + Vec3::new(low, 0.0, 4.6)) };
        }
        if off.x * way > 7.4 && !inside {
            return go(way * 7.0, 4.6);
        }
        let slams = w.solo() || b.i == 0;
        if !slams {
            if inside {
                return leave();
            }
            // 바닥이 어느 쪽으로 구르든 바라는 쪽이 들렸을 때, 들린 쪽의 낮은 고리를 맨다.
            let west = c.westward() == (want > 0.0);
            let goal = if want > 0.0 { std::f32::consts::FRAC_PI_3 } else { std::f32::consts::FRAC_PI_6 };
            let ready = c.speed.abs() > 0.004 && west && (c.angle.rem_euclid(std::f32::consts::FRAC_PI_2) - goal).abs() < 0.35;
            let ring = c.rings().map(|r| w.level.anchors[r].pos).filter(|r| (r.x - at.x) * want < -2.0).min_by(|a, b| a.y.total_cmp(&b.y)).expect("고리는 네 모서리에 있다");
            let (stick, aimed) = line_up(w, b.i, Vec3::new(at.x + want * 3.4, y, 4.6), ring);
            return Input { stick, ..b.cast(Spell::Vine, aimed && ready) };
        }
        if !inside {
            return if c.speed == 0.0 && (off.x + up * 2.0).abs() < 1.5 { b.walk(at + Vec3::new(-up * 2.0, 0.0, -1.0)) } else { go(-up * 2.0, 4.4) };
        }
        let spot = want * 3.7;
        if (off.x - spot).abs() > if p.ground.is_some() { 0.8 } else { 1.4 } || (off.z + 1.0).abs() > 1.2 {
            return b.walk(at + Vec3::new(spot, 0.0, -1.0));
        }
        let mate = w.players[1].as_ref().filter(|m| !w.solo() && m.active());
        let waits = mate.is_some_and(|m| (m.pos.x - at.x).abs() > 6.0 || m.pos.z < 2.4 || (m.pos.y - y).abs() > 2.0);
        self.thump(c.speed == 0.0 && !waits && !(c.caught() && c.westward() == (want > 0.0)))
    }
}
