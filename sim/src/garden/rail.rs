//! 앞마당의 활주로. 세 가닥 레일을 타고 성 둘레를 돌아 마른 물터로 내려온다. 단단한 상자를 하나도 놓지 않으므로 예전 저장이 그대로 이어진다.
//! 둘은 한 빠르기로 함께 나아가 한 화면에 담기고, 저마다 가닥을 옮기고 뛰고 숙인다. 놓쳐도 잠시 뒤 레일로 돌아온다.

use std::sync::LazyLock;

use glam::Vec3;

use super::works::Stand;
use crate::camera::Pose;
use crate::current::Current;
use crate::rpg::Event;
use crate::{DT, Input, RADIUS, World};

/// 가닥 사이의 거리. 가닥은 왼쪽부터 0, 1, 2다.
pub const APART: f32 = 2.2;
/// 올라타는 자리의 가운데와, 그 둘레.
pub const PLATFORM: (Vec3, f32) = (Vec3::new(33.0, 0.0, 23.6), 3.6);

/// 레일의 윗면이 지나는 점들.
static LINE: LazyLock<Current> = LazyLock::new(|| {
    Current::new(&[&[
        [36.0, 0.9, 25.8], [46.0, 1.6, 29.0], [58.0, 3.0, 30.5], [72.0, 5.6, 30.5], [84.0, 9.0, 24.0], [88.5, 12.5, 11.0], [88.0, 15.5, -2.0], [84.0, 18.5, -14.0], [73.0, 21.0, -18.5], [56.0, 22.0, -18.0], [41.0, 20.5, -15.0],
        [33.5, 18.0, -6.0], [35.0, 14.5, 6.0], [45.0, 10.0, 19.0], [59.0, 4.0, 33.0], [66.0, -2.5, 46.0], [57.0, -7.0, 56.0], [40.0, -8.0, 57.0], [22.0, -5.0, 51.0], [10.0, 1.0, 40.0], [8.0, 8.0, 26.0], [10.0, 15.0, 13.0], [18.0, 21.0, 4.5],
        [32.0, 25.0, 3.0], [48.0, 26.5, 5.0], [64.0, 28.5, 3.0], [76.0, 30.0, 2.0], [86.0, 29.5, 9.0], [86.0, 26.0, 22.0], [74.0, 21.5, 31.0], [58.0, 17.0, 33.0], [42.0, 12.5, 30.0], [31.0, 8.0, 21.0], [31.0, 4.6, 10.0], [37.0, 3.2, 8.8],
    ]
    .map(Vec3::from_array)])
});

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Snag {
    /// 이만큼 끊겼다. 뛰어 건넌다.
    Gap(f32),
    /// 가시덩굴이 감겼다. 다른 가닥으로 옮긴다.
    Thorn,
    /// 낮게 떨어진 들보. 숙인다.
    Beam,
    /// 쇠창살. 짝이 지나며 친 종이 연다.
    Grille,
}

/// 막는 것마다 놓인 거리와, 막힌 가닥들.
pub const SNAGS: [(f32, [bool; 3], Snag); 22] = {
    const ALL: [bool; 3] = [true; 3];
    const L: [bool; 3] = [true, false, false];
    const M: [bool; 3] = [false, true, false];
    const R: [bool; 3] = [false, false, true];
    const LM: [bool; 3] = [true, true, false];
    const MR: [bool; 3] = [false, true, true];
    const LR: [bool; 3] = [true, false, true];
    [
        (52.0, ALL, Snag::Gap(5.0)), (76.0, M, Snag::Thorn), (94.0, LM, Snag::Thorn), (114.0, ALL, Snag::Beam),
        // 뒤꼍: 가운데가 끊겨 둘이 갈라진다.
        (132.0, M, Snag::Gap(44.0)), (168.0, LR, Snag::Grille), (190.0, ALL, Snag::Gap(6.0)), (208.0, LR, Snag::Thorn), (226.0, MR, Snag::Thorn), (242.0, ALL, Snag::Beam),
        // 물터 위를 가로질러 절벽 밑으로 떨어진다.
        (262.0, ALL, Snag::Gap(6.0)), (284.0, L, Snag::Thorn), (298.0, M, Snag::Thorn), (312.0, R, Snag::Thorn),
        // 오르막에서 다시 갈라진다.
        (330.0, M, Snag::Gap(46.0)), (342.0, LR, Snag::Beam), (372.0, LR, Snag::Grille), (392.0, ALL, Snag::Gap(6.0)), (410.0, LM, Snag::Thorn),
        // 마지막 내리막
        (428.0, ALL, Snag::Beam), (446.0, MR, Snag::Thorn), (464.0, ALL, Snag::Gap(7.0)),
    ]
};
/// 종이 걸린 거리. 왼쪽과 오른쪽 가닥에 하나씩이고, 저마다 건너편 가닥의 창살을 연다. 창살과 차례가 같다.
pub const BELLS: [f32; 2] = [148.0, 356.0];
/// 종에 손이 닿는 앞뒤 거리.
const STRIKE: [f32; 2] = [7.0, 2.5];

/// 옆으로 비켜서서 성을 보여 주는 구간: 처음과 끝, 몸에서 오른쪽, 위, 뒤로 물러난 만큼.
const SWINGS: [(f32, f32, Vec3); 5] = [
    (20.0, 60.0, Vec3::new(7.0, 5.0, 10.0)),
    (250.0, 290.0, Vec3::new(-4.0, 7.0, 12.0)),
    (300.0, 345.0, Vec3::new(-10.0, 4.0, 10.0)),
    (396.0, 440.0, Vec3::new(8.0, 5.0, 11.0)),
    (450.0, 496.0, Vec3::new(-7.0, 7.0, 12.0)),
];
const BEHIND: Vec3 = Vec3::new(0.0, 4.3, 8.4);

/// 뛰는 빠르기와 떨어지는 가속. 빠르기 15에서 12m를 난다.
const HOP: f32 = 10.4;
const FALL: f32 = 26.0;
/// 내려서기 직전에 누른 점프를 기억하는 틱과, 끊긴 끝에서 눈감아 주는 거리.
const BUFFER: u32 = 9;
const MERCY: f32 = 0.7;
/// 놓친 뒤 돌아올 때까지와, 돌아온 뒤 아무것에도 걸리지 않는 틱.
const LOST: u32 = 45;
const GRACE: u32 = 80;
/// 레일로 뛰어오르는 틱.
pub const LEAP: u32 = 34;

#[derive(Clone, Copy, Default, Debug)]
pub struct Rider {
    pub lane: i32,
    /// 가운데 가닥에서 오른쪽으로 벗어난 만큼(가닥).
    pub side: f32,
    pub high: f32,
    up: f32,
    pub duck: bool,
    jump: u32,
    pub lost: u32,
    grace: u32,
    /// 올라타기 시작한 자리와, 그 뒤 흐른 틱. 0이면 아직 타지 않았다.
    from: Vec3,
    pub age: u32,
    held: Input,
    /// 놓친 수.
    pub slips: u32,
}

#[derive(Clone, Debug)]
pub struct Trip {
    pub far: f32,
    pub speed: f32,
    pub age: u32,
    pub riders: [Rider; 2],
    /// 창살마다 왼쪽과 오른쪽이 열렸는지.
    pub open: [[bool; 2]; BELLS.len()],
    /// 창살이 올라간 정도.
    pub lift: [[f32; 2]; BELLS.len()],
    from: Pose,
}

pub fn length() -> f32 {
    LINE.length(0)
}

/// 가운데에서 오른쪽으로 `side`가닥 비켜난 레일의 윗면. 가닥은 늘 수평으로 나란하다.
pub fn at(far: f32, side: f32) -> Vec3 {
    LINE.at(0, far) + right(far) * side * APART
}

pub fn way(far: f32) -> Vec3 {
    LINE.way(0, far)
}

pub fn right(far: f32) -> Vec3 {
    way(far).cross(Vec3::Y).normalize()
}

/// 이 거리에서 `lane`번째 가닥이 끊겼는지.
pub fn broken(far: f32, lane: usize) -> bool {
    SNAGS.iter().any(|(from, lanes, snag)| lanes[lane] && matches!(snag, Snag::Gap(long) if (*from..from + long).contains(&far)))
}

/// 창살의 차례.
pub fn grille(far: f32) -> usize {
    SNAGS.iter().filter(|s| s.2 == Snag::Grille && s.0 < far).count()
}

/// 둘이 앞뒤로 조금 어긋나 같은 가닥에서도 겹치지 않는다.
fn ahead(i: usize, solo: bool) -> f32 {
    if solo { 0.0 } else { [0.9, -0.9][i] }
}

impl Trip {
    fn new(from: Pose) -> Self {
        let lanes = [0, 2].map(|lane| Rider { lane, side: lane as f32 - 1.0, ..Rider::default() });
        Self { far: 0.0, speed: 0.0, age: 0, riders: lanes, open: Default::default(), lift: Default::default(), from }
    }

    /// `i`의 가닥에서 다음에 막는 것과 그 거리. 종은 창살보다 먼저다.
    pub fn next(&self, i: usize) -> Option<(f32, Snag)> {
        let lane = self.riders[i].lane as usize;
        let left = |s: &&(f32, [bool; 3], Snag)| s.1[lane] && s.0 + if let Snag::Gap(long) = s.2 { long } else { 0.0 } > self.far;
        SNAGS.iter().filter(left).find(|s| s.2 != Snag::Grille || !self.open[grille(s.0)][lane / 2]).map(|s| (s.0 - self.far, s.2))
    }

    /// 막힌 가닥에서 옮길 만한 가까운 쪽. 왼쪽이면 -1이다.
    pub fn aside(&self, i: usize) -> i32 {
        let lane = self.riders[i].lane;
        let shut = |lane: i32| !(0..3).contains(&lane) || SNAGS.iter().any(|s| s.1[lane as usize] && s.2 == Snag::Thorn && (-1.0..15.0).contains(&(s.0 - self.far))) || broken(self.far + 14.0, lane as usize);
        [-1, 1, -2, 2].into_iter().find(|d| !shut(lane + d)).map_or(1, i32::signum)
    }

    /// 지금 손이 닿는 종의 차례.
    pub fn bell(&self, i: usize) -> Option<usize> {
        let r = &self.riders[i];
        let near = |far: f32| (far - STRIKE[0]..far + STRIKE[1]).contains(&self.far);
        BELLS.iter().position(|far| r.lane != 1 && r.lost == 0 && near(*far)).filter(|n| !self.open[*n][1 - r.lane as usize / 2])
    }

    fn view(&self) -> Pose {
        let mut off = BEHIND;
        for (from, to, wide) in SWINGS {
            // 비켜서고 돌아오는 데 18m씩 쓴다.
            let part = ((self.far - from) / 18.0).min((to - self.far) / 18.0).clamp(0.0, 1.0);
            off = off.lerp(wide, part * part * (3.0 - 2.0 * part));
        }
        // 굽이에서 눈이 홱 돌지 않게 앞뒤의 방향을 고르게 섞는다.
        let mean = |by: [f32; 5]| (by.map(|d| way(self.far + d).with_y(0.0)).iter().sum::<Vec3>()).normalize();
        let dir = mean([-8.0, -4.0, 0.0, 4.0, 8.0]);
        let aside = dir.cross(Vec3::Y);
        let eye = at(self.far, 0.0) + aside * off.x + Vec3::Y * (off.y - way(self.far).y * off.z * 0.7) - dir * off.z;
        let bend = way(self.far + 7.0).cross(way(self.far - 3.0)).y;
        let pose = Pose { eye, target: at(self.far + 7.0, 0.0) + Vec3::Y * 0.8, lens: 62.0 + (self.speed - 15.0).max(0.0) * 1.2, roll: (bend * 0.35).clamp(-0.16, 0.16) };
        let part = (self.age as f32 / 50.0).min(1.0);
        self.from.lerp(pose, part * part * (3.0 - 2.0 * part))
    }
}

impl World {
    pub fn trip(&self) -> Option<&Trip> {
        self.level.floor.as_ref()?.garden.trip.as_ref()
    }

    pub(super) fn embark(&mut self) {
        let from = self.cameras[self.players.iter().position(Option::is_some).unwrap_or(0)].pose();
        self.level.floor_mut().garden.trip = Some(Trip::new(from));
        self.notify(Event::Cue(4), PLATFORM.0 + Vec3::Y);
    }

    /// 레일 위를 함께 나아간다.
    pub(super) fn step_trip(&mut self) {
        let calm = if self.calm { 0.78 } else { 1.0 };
        let Some(trip) = &mut self.level.floor_mut().garden.trip else { return };
        trip.age += 1;
        for (lift, open) in trip.lift.iter_mut().flatten().zip(trip.open.iter().flatten()) {
            *lift += (f32::from(u8::from(*open)) - *lift) * 0.12;
        }
        if trip.age < LEAP {
            return;
        }
        let left = length() - trip.far;
        let goal = if left < 24.0 { 9.0 } else { (15.5 - way(trip.far).y * 9.0).clamp(12.5, 21.0) } * calm;
        trip.speed += (goal - trip.speed).clamp(-9.0 * DT, 8.0 * DT);
        trip.far += trip.speed * DT;
        let (far, age) = (trip.far, trip.age);
        if age % 9 == 0 && let Some(at) = self.players.iter().flatten().find(|p| p.grind.is_some_and(|g| g.on)).map(|p| p.pos - Vec3::Y * RADIUS) {
            self.notify(Event::Cue(5), at);
        }
        if far >= length() {
            self.level.floor_mut().garden.trip = None;
            let vel = way(length()) * 8.0 + Vec3::Y * 7.0;
            for p in self.players.iter_mut().flatten().filter(|p| p.active()) {
                p.grind = None;
                p.alight(vel);
            }
            self.notify(Event::Cue(9), at(length(), 0.0) + Vec3::Y);
        }
    }

    /// 레일에 탄 사람의 한 틱. 타고 있으면 `true`.
    pub(crate) fn grind(&mut self, i: usize, input: Input) -> bool {
        let solo = self.solo();
        let mate = self.trip().is_some_and(|t| self.players[1 - i].as_ref().is_some_and(|p| p.active()) && t.riders[1 - i].lost == 0);
        let Some(Trip { far, open, riders, .. }) = self.level.floor.as_mut().and_then(|f| f.garden.trip.as_mut()) else { return false };
        let (Some(p), r) = (&mut self.players[i], &mut riders[i]) else { return false };
        let (far, before) = (*far + ahead(i, solo), std::mem::replace(&mut r.held, input));
        let mut cue = None;
        if r.age == 0 {
            // 막 올라타거나, 가는 중에 들어온 사람이다. 누르고 있던 것은 새로 누른 것이 아니다.
            (r.from, r.held) = (p.pos, input);
            p.let_go();
        }
        r.age += 1;
        let tilt = |v: f32| if v.abs() > 0.5 { v.signum() as i32 } else { 0 };
        let ready = r.age > LEAP;
        let press = |f: fn(&Input) -> bool| ready && f(&input) && !f(&before);
        let turn = if ready && tilt(input.stick.x) != tilt(before.stick.x) { tilt(input.stick.x) } else { 0 };
        r.grace = r.grace.saturating_sub(1);
        if r.lost > 0 {
            r.lost -= 1;
            r.up -= FALL * DT;
            r.high += r.up * DT;
            if r.lost == 0 {
                (r.high, r.up, r.grace) = (3.0, 0.0, GRACE);
                p.pos = at(far, r.side) + Vec3::Y * (RADIUS + r.high);
                p.prev_pos = p.pos;
            }
        } else {
            r.lane = (r.lane + turn).clamp(0, 2);
            let off = r.lane as f32 - 1.0 - r.side;
            r.side += off * 0.2;
            let stands = r.high <= 0.0;
            r.jump = if press(|i| i.jump) { BUFFER } else { r.jump.saturating_sub(1) };
            if stands && r.jump > 0 {
                (r.up, r.jump) = (HOP, 0);
                cue = Some(6);
            }
            let low = input.roll || input.stick.y < -0.5;
            // 떠서 숙이면 얼른 내려온다.
            r.up -= FALL * if low && !stands && r.up < HOP * 0.6 { 2.4 } else { 1.0 } * DT;
            r.high += r.up * DT;
            if r.high <= 0.0 {
                (r.high, r.up) = (0.0, 0.0);
            }
            r.duck = low && r.high < 0.6;
            let lane = (r.side.round() + 1.0) as usize;
            if press(|i| i.attack)
                && let Some(n) = BELLS.iter().position(|b| (b - STRIKE[0]..b + STRIKE[1]).contains(&far)).filter(|_| lane != 1)
            {
                // 짝이 없거나 놓친 동안에는 하나로 둘 다 열린다.
                open[n][1 - lane / 2] = true;
                open[n][lane / 2] |= !mate;
                cue = Some(7);
            }
            let hit = SNAGS.iter().any(|(from, lanes, snag)| lanes[lane] && match snag {
                Snag::Gap(long) => r.high <= 0.0 && (from + MERCY..from + long - MERCY).contains(&far),
                Snag::Thorn => (far - from).abs() < 0.7,
                Snag::Beam => (far - from).abs() < 0.5 && !r.duck,
                Snag::Grille => (far - from).abs() < 0.4 && !open[grille(*from)][lane / 2],
            });
            if hit && r.grace == 0 && ready {
                (r.lost, r.up, r.duck) = (LOST, 5.0, false);
                r.slips += 1;
                cue = Some(8);
            }
        }
        let rail = at(far, r.side) + Vec3::Y * (RADIUS + r.high);
        let part = (r.age as f32 / LEAP as f32).min(1.0);
        p.pos = if part < 1.0 { r.from.lerp(rail, part) + Vec3::Y * 2.6 * 4.0 * part * (1.0 - part) } else { rail };
        p.vel = (p.pos - p.prev_pos) / DT;
        p.facing = way(far).with_y(0.0).normalize();
        let on = part >= 1.0 && r.high <= 0.0 && r.lost == 0;
        p.grind = Some(crate::Grind { on, duck: r.duck, lean: (r.lane as f32 - 1.0 - r.side).clamp(-1.0, 1.0) });
        if r.lost > 0 || r.grace > 0 {
            p.invulnerable = p.invulnerable.max(2 + r.grace);
        }
        (p.ground, p.rolling, p.dash, p.flip, p.coyote, p.jump_buffer) = (None, false, 0, 0, 0, 0);
        (p.pounding, p.gliding, p.air_jump, p.dash_ready, p.hook) = (false, false, true, true, None);
        p.held = input;
        let at = p.pos;
        if let Some(cue) = cue {
            self.notify(Event::Cue(cue), at);
        }
        true
    }

    /// 활주와 놀이가 온 화면을 쓰는 동안의 화면.
    pub(crate) fn staged_view(&self) -> Option<Pose> {
        self.trip().map(Trip::view).or_else(|| self.bout().map(super::scramble::Bout::view))
    }
}

/// 활주로 곁에 섰는지.
pub(super) fn beside(p: Vec3) -> Option<Stand> {
    ((p - PLATFORM.0).with_y(0.0).length() < PLATFORM.1 && p.y < 3.0).then_some(Stand::Rail)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::castle::Place;
    use crate::level::{Level, Look};
    use crate::rpg::Skill;

    pub fn world(players: &[usize]) -> World {
        let mut w = World::new(Level::of(Place::Garden));
        w.story = false;
        players.iter().for_each(|&i| w.join(i));
        (0..5).for_each(|_| w.step([Input::IDLE; 2]));
        w
    }

    pub fn put(w: &mut World, feet: Vec3) {
        for (i, p) in w.players.iter_mut().enumerate() {
            let Some(p) = p else { continue };
            (p.pos, p.vel) = (feet + Vec3::new(i as f32, RADIUS, 0.0), Vec3::ZERO);
        }
        (0..20).for_each(|_| w.step([Input::IDLE; 2]));
    }

    /// 누르면 떠난다.
    fn go(players: &[usize]) -> World {
        let mut w = world(players);
        put(&mut w, PLATFORM.0);
        assert!(w.trip().is_none());
        w.step([Input { special: true, ..Input::IDLE }; 2]);
        w.step([Input::IDLE; 2]);
        assert!(w.trip().is_some(), "{players:?}");
        w
    }

    /// 앞을 보고 타는 사람. 화면에 보이는 것만 쓴다.
    pub fn pilot(w: &World, i: usize) -> Input {
        let (Some(t), Some(p)) = (w.trip(), &w.players[i]) else { return Input::IDLE };
        let r = &t.riders[i];
        if t.far < 5.0 {
            return Input::IDLE;
        }
        let mut input = Input { attack: t.bell(i).is_some() && !p.held.attack, ..Input::IDLE };
        let far = t.far + ahead(i, w.solo());
        let shut = |lane: usize, reach: f32| SNAGS.iter().any(|(from, lanes, snag)| {
            let ahead = from - far;
            lanes[lane] && match snag { Snag::Thorn => (-1.0..reach).contains(&ahead), Snag::Gap(long) => *long > 20.0 && ahead < reach && ahead > -long, _ => false }
        });
        let want = |lane: i32, reach: f32| (0..3).contains(&lane) && !shut(lane as usize, reach);
        // 가운데가 길게 끊기기 전에 저마다의 쪽으로 갈라선다.
        let split = SNAGS.iter().any(|(from, _, snag)| matches!(snag, Snag::Gap(long) if *long > 20.0) && (0.0..17.0).contains(&(from - far)));
        let by = [0, 2][i] - r.lane;
        if split && by != 0 && p.held.stick.x == 0.0 {
            input.stick.x = by.signum() as f32;
            return input;
        }
        // 둘이 갈라지게 1P는 왼쪽, 2P는 오른쪽을 좋아한다.
        let first = if i == 0 { [-1, 1, -2, 2] } else { [1, -1, 2, -2] };
        if shut(r.lane as usize, 15.5) && p.held.stick.x == 0.0 && let Some(by) = first.into_iter().find(|d| want(r.lane + d, 15.5) && want(r.lane + d.signum(), 6.0)) {
            input.stick.x = by.signum() as f32;
        }
        match t.next(i) {
            Some((ahead, Snag::Gap(long))) if long < 20.0 && ahead < 1.8 => input.jump = !p.held.jump,
            _ => {}
        }
        input.roll = SNAGS.iter().any(|s| s.2 == Snag::Beam && s.1[r.lane as usize] && (-1.5..4.0).contains(&(s.0 - far)));
        input
    }

    /// 혼자여도 둘이어도 한 번도 놓치지 않고 탈 수 있고, 아무것도 하지 않아도 끝에 닿는다. 능력을 하나도 배우지 않은 채다.
    #[test]
    fn the_ride_can_be_cleared_alone_and_together() {
        for (players, idle) in [(&[0][..], false), (&[1], false), (&[0, 1], false), (&[0], true), (&[0, 1], true)] {
            let mut w = go(players);
            assert!(!w.can(Skill::Beast));
            let mut slips = [0; 2];
            while let Some(t) = w.trip() {
                let now = t.riders.map(|r| r.slips);
                if !idle && now != slips {
                    println!("{players:?} {:.0} {now:?} {:?}", t.far, t.riders.map(|r| r.lane));
                }
                slips = now;
                assert!(w.time() < 60 * 90, "{players:?} {}", t.far);
                w.step(if idle { [Input::IDLE; 2] } else { [pilot(&w, 0), pilot(&w, 1)] });
            }
            println!("{players:?} {idle}: {:.1}초, 놓침 {slips:?}", w.time() as f32 / 60.0);
            assert!(idle == (slips != [0; 2]), "{players:?} {slips:?}");
            (0..90).for_each(|_| w.step([Input::IDLE; 2]));
            let (mid, [rim, _], _) = super::super::yard::BASIN;
            for p in w.players.iter().flatten() {
                assert!(p.active() && p.ground.is_some() && p.grind.is_none() && (p.pos - mid).with_y(0.0).length() < rim + 2.0, "{}", p.pos);
            }
            assert!(w.falls == 0 && w.faints == 0);
        }
    }

    /// 종은 건너편을 연다. 둘이 한쪽에만 몰리면 창살에 걸리고, 혼자면 하나로 둘 다 열린다.
    #[test]
    fn a_bell_opens_the_other_rail() {
        for (players, own) in [(&[0][..], true), (&[0, 1], false)] {
            let mut w = go(players);
            while w.trip().unwrap().far < BELLS[0] - 1.0 {
                w.step([pilot(&w, 0), pilot(&w, 1)]);
                w.level.floor_mut().garden.trip.as_mut().unwrap().open = Default::default();
            }
            let side = w.trip().unwrap().riders[0].lane as usize / 2;
            w.step([Input::IDLE; 2]);
            w.step([Input { attack: true, ..Input::IDLE }, Input::IDLE]);
            let open = w.trip().unwrap().open[0];
            assert_eq!([open[side], open[1 - side]], [own, true], "{players:?}");
        }
    }

    /// 짝이 함께 눌러야 떠난다.
    #[test]
    fn both_must_be_ready() {
        let mut w = world(&[0, 1]);
        put(&mut w, PLATFORM.0);
        for i in [0, 1] {
            assert!(w.trip().is_none());
            let mut inputs = [Input::IDLE; 2];
            inputs[i].special = true;
            w.step(inputs);
            w.step([Input::IDLE; 2]);
        }
        assert!(w.trip().is_some());
    }

    /// 레일은 방의 벽과 단에 닿지 않고, 화면은 늘 탄 사람을 보며 튀지 않는다. 사이가 넉넉해 앞의 것을 보고 답할 틈이 있다.
    #[test]
    fn the_track_is_clear_and_in_sight() {
        let mut w = go(&[0, 1]);
        println!("길이 {:.0}", length());
        let bad: Vec<_> = (0..(length() * 2.0) as u32).map(|n| n as f32 / 2.0).filter(|far| *far > 8.0 && *far < length() - 12.0).flat_map(|far| [-1.0, 0.0, 1.0].map(|side| (far, at(far, side) + Vec3::Y * 1.2))).filter_map(|(far, spot)| {
            let b = w.level.blocks.iter().find(|b| b.solid() && b.look != Look::Unseen && b.push_out(spot, 1.1).is_some())?;
            Some(format!("{far} {spot:.1} {:?} {}", b.look, b.center))
        }).collect();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(SNAGS.last().unwrap().0 < length() - 26.0, "{}", length());
        // 이어진 둘 사이가 같은 가닥에서 반 초보다 길다.
        for lane in 0..3 {
            let mine: Vec<_> = SNAGS.iter().filter(|s| s.1[lane]).collect();
            for pair in mine.windows(2) {
                let end = pair[0].0 + if let Snag::Gap(long) = pair[0].2 { long } else { 0.0 };
                assert!(pair[1].0 - end >= 8.0 || end - pair[0].0 > 20.0, "{lane} {pair:?}");
            }
        }
        let mut last: Option<Pose> = None;
        let mut hidden = vec![];
        while let Some(t) = w.trip() {
            let (far, pose) = (t.far, w.cameras[0].pose());
            assert!(w.one_screen || t.age < 2);
            if let Some(before) = last.filter(|_| t.age > 60) {
                let turn = (pose.target - pose.eye).angle_between(before.target - before.eye);
                assert!(pose.eye.distance(before.eye) < 0.75 && turn < 0.05, "{far}: {} {turn}", pose.eye.distance(before.eye));
                for p in w.players.iter().flatten() {
                    let seen = crate::camera::report::sees([pose.eye, pose.target], pose.lens, 16.0 / 9.0, p.pos);
                    let shut = w.level.blocks.iter().filter(|b| b.solid() && b.look != Look::Unseen).find(|b| b.ray(p.pos, pose.eye - p.pos).is_some_and(|(t, _)| t < 1.0));
                    if !seen || shut.is_some() {
                        hidden.push(format!("{far:.0} {seen} {:?}", shut.map(|b| (b.look, b.center))));
                    }
                }
            }
            last = Some(pose);
            w.step([pilot(&w, 0), pilot(&w, 1)]);
        }
        assert!(hidden.is_empty(), "{}\n{}", hidden.len(), hidden.iter().step_by(12).cloned().collect::<Vec<_>>().join("\n"));
    }

    /// 가는 중에 짝이 나가거나 들어와도 이어진다.
    #[test]
    fn a_partner_may_come_and_go_on_the_way() {
        let mut w = go(&[0, 1]);
        (0..300).for_each(|_| w.step([pilot(&w, 0), pilot(&w, 1)]));
        w.leave(1);
        (0..300).for_each(|_| w.step([pilot(&w, 0), Input::IDLE]));
        assert!(w.trip().is_some() && w.solo());
        w.join(1);
        (0..120).for_each(|_| w.step([pilot(&w, 0), pilot(&w, 1)]));
        let [a, b] = w.players.each_ref().map(|p| p.as_ref().unwrap().pos);
        assert!(w.trip().is_some() && a.distance(b) < 12.0, "{a} {b}");
    }
}
