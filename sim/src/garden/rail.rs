//! 나무 꼭대기에서 긴 풀밭으로 가는 활주로. 세 가닥 레일을 타고 나무를 감아 내려간다. 처음에는 꼭대기의 문이 곧 활주로이고, 그 뒤로는 골라 타는 지름길이다.
//! 단단한 상자를 하나도 놓지 않으므로 예전 저장이 그대로 이어진다.
//! 둘은 한 빠르기로 함께 나아가 한 화면에 담기고, 저마다 가닥을 옮기고 뛰고 숙인다. 놓쳐도 잠시 뒤 레일로 돌아온다.

use std::f32::consts::FRAC_PI_4;
use std::sync::LazyLock;

use glam::Vec3;

use super::works::Stand;
use super::{SPANS, TREE, tree};
use crate::camera::Pose;
use crate::castle::DOOR_REACH;
use crate::current::Current;
use crate::rpg::Event;
use crate::shop::Way;
use crate::{DT, Input, RADIUS, World};

/// 가닥 사이의 거리. 가닥은 왼쪽부터 0, 1, 2다.
pub const APART: f32 = 2.2;
/// 나무 줄기의 한가운데. 레일의 자리는 모두 여기서부터 잰다.
const TRUNK: f32 = SPANS[1][0] + tree::AXIS;
/// 올라타는 자리의 가운데와, 그 둘레. 나무 꼭대기에 있다.
pub const PLATFORM: (Vec3, f32) = (Vec3::new(TRUNK + 4.0, 50.0, 4.0), 2.0);
/// 줄기에서 레일까지. 모서리에서는 방을 따라 더 멀어진다.
const AROUND: f32 = 27.5;
/// 45도를 돌 때마다의 높이. 꼭대기의 북동쪽에서 시작해 두 바퀴 반을 감고 내려간다. 가지 끝이 나온 높이는 비켜 간다.
const HEIGHTS: [f32; 20] = [46.0, 41.0, 37.5, 37.0, 39.0, 40.5, 36.5, 31.0, 25.0, 20.5, 18.0, 19.5, 19.0, 17.0, 20.0, 19.5, 15.5, 10.5, 5.5, 3.0];

/// 레일 한 벌과 그 위에 놓인 것들. 정원의 나무와 너새의 지붕이 저마다 하나씩 둔다.
#[derive(Debug)]
pub struct Course {
    /// 레일의 윗면이 지나는 점들.
    pub line: LazyLock<Current>,
    /// 막는 것마다 놓인 거리와, 막힌 가닥들.
    pub snags: &'static [(f32, [bool; 3], Snag)],
    /// 치면 건너편 가닥의 창살을 여는 것이 걸린 거리. 왼쪽과 오른쪽 가닥에 하나씩이고, 창살과 차례가 같다.
    pub bells: [f32; 2],
    /// 옆으로 비켜서서 둘레를 보여 주는 구간: 처음과 끝, 몸에서 오른쪽, 위, 뒤로 물러난 만큼.
    pub swings: &'static [(f32, f32, Vec3)],
    /// 끝이 바닥으로 이어져 그대로 내려선다. 아니면 어두워지며 문으로 든다.
    pub lands: bool,
}

pub static COURSE: Course = Course { line: LazyLock::new(coil), snags: &SNAGS, bells: BELLS, swings: &SWINGS, lands: false };

fn coil() -> Current {
    let start = [[7.0, 51.0, 3.6], [13.0, 51.2, 3.4], [19.5, 50.4, 0.6], [25.0, 48.8, -8.0]];
    let coil = HEIGHTS.iter().enumerate().map(|(n, y)| {
        let (sin, cos) = ((n + 1) as f32 * FRAC_PI_4).sin_cos();
        let far = AROUND / (sin.powi(4) + cos.powi(4)).powf(0.25);
        [far * cos, *y, -far * sin]
    });
    let points: Vec<Vec3> = start.into_iter().chain(coil).chain([[-27.5, 2.8, 14.0], [-27.5, 2.8, 29.0]]).map(|p| Vec3::from_array(p) + Vec3::X * TRUNK).collect();
    Current::new(&[&points])
}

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

const SNAGS: [(f32, [bool; 3], Snag); 22] = {
    const ALL: [bool; 3] = [true; 3];
    const L: [bool; 3] = [true, false, false];
    const M: [bool; 3] = [false, true, false];
    const R: [bool; 3] = [false, false, true];
    const LM: [bool; 3] = [true, true, false];
    const MR: [bool; 3] = [false, true, true];
    const LR: [bool; 3] = [true, false, true];
    [
        (52.0, ALL, Snag::Gap(5.0)), (76.0, M, Snag::Thorn), (94.0, LM, Snag::Thorn), (114.0, ALL, Snag::Beam),
        // 가운데가 끊겨 둘이 갈라진다.
        (132.0, M, Snag::Gap(44.0)), (168.0, LR, Snag::Grille), (190.0, ALL, Snag::Gap(6.0)), (208.0, LR, Snag::Thorn), (226.0, MR, Snag::Thorn), (242.0, ALL, Snag::Beam),
        // 밑의 바퀴로 떨어진다.
        (262.0, ALL, Snag::Gap(6.0)), (284.0, L, Snag::Thorn), (298.0, M, Snag::Thorn), (312.0, R, Snag::Thorn),
        // 오르막에서 다시 갈라진다.
        (330.0, M, Snag::Gap(46.0)), (342.0, LR, Snag::Beam), (372.0, LR, Snag::Grille), (392.0, ALL, Snag::Gap(6.0)), (410.0, LM, Snag::Thorn),
        // 마지막 내리막
        (428.0, ALL, Snag::Beam), (446.0, MR, Snag::Thorn), (464.0, ALL, Snag::Gap(7.0)),
    ]
};
/// 종이 걸린 거리.
const BELLS: [f32; 2] = [148.0, 356.0];
/// 종에 손이 닿는 앞뒤 거리.
const STRIKE: [f32; 2] = [7.0, 2.5];

const SWINGS: [(f32, f32, Vec3); 2] = [
    (14.0, 70.0, Vec3::new(-6.0, 6.0, 11.0)),
    (440.0, 490.0, Vec3::new(2.0, 6.5, 12.0)),
];
const BEHIND: Vec3 = Vec3::new(0.0, 4.3, 8.4);

/// 뛰는 빠르기와 떨어지는 가속. 빠르기 15에서 12m를 난다.
const HOP: f32 = 10.4;
const FALL: f32 = 26.0;
/// 레일의 끝에서 이만큼 앞부터 나란히 선다.
const BERTH: f32 = 9.0;
/// 옆 가닥으로 공중제비를 돌아 넘어가는 틱과, 그동안 몸을 끌어내리는 가속. 70cm쯤 뜬다.
const SWAP: u32 = 24;
const TUCK: f32 = 36.0;
/// 내려서기 직전에 누른 점프를 기억하는 틱과, 끊긴 끝에서 눈감아 주는 거리.
const BUFFER: u32 = 9;
const MERCY: f32 = 0.7;
/// 놓친 뒤 돌아올 때까지와, 돌아온 뒤 아무것에도 걸리지 않는 틱.
const LOST: u32 = 45;
const GRACE: u32 = 80;
/// 끝을 이만큼 남기고 화면이 어두워진다. 다 가려질 때까지 계속 달린다.
const DUSK: f32 = 16.0;
/// 레일로 뛰어오르는 틱.
pub const LEAP: u32 = 34;

#[derive(Clone, Copy, Default, Debug)]
pub struct Rider {
    pub lane: i32,
    /// 가운데 가닥에서 오른쪽으로 벗어난 만큼(가닥).
    pub side: f32,
    pub high: f32,
    up: f32,
    /// 가닥을 넘어가는 데 남은 틱과 바퀴, 그동안 뜬 높이와 빠르기.
    swap: u32,
    flip: f32,
    hover: [f32; 2],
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
    pub course: &'static Course,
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

impl Course {
    pub fn length(&self) -> f32 {
        self.line.length(0)
    }

    /// 가운데에서 오른쪽으로 `side`가닥 비켜난 레일의 윗면. 가닥은 늘 수평으로 나란하다.
    pub fn at(&self, far: f32, side: f32) -> Vec3 {
        self.line.at(0, far) + self.right(far) * side * APART
    }

    pub fn way(&self, far: f32) -> Vec3 {
        self.line.way(0, far)
    }

    pub fn right(&self, far: f32) -> Vec3 {
        self.way(far).cross(Vec3::Y).normalize()
    }

    /// 이 거리에서 `lane`번째 가닥이 끊겼는지.
    pub fn broken(&self, far: f32, lane: usize) -> bool {
        self.snags.iter().any(|(from, lanes, snag)| lanes[lane] && matches!(snag, Snag::Gap(long) if (*from..from + long).contains(&far)))
    }

    /// 창살의 차례.
    pub fn grille(&self, far: f32) -> usize {
        self.snags.iter().filter(|s| s.2 == Snag::Grille && s.0 < far).count()
    }
}

/// 둘이 앞뒤로 조금 어긋나 같은 가닥에서도 겹치지 않는다.
fn ahead(i: usize, solo: bool) -> f32 {
    if solo { 0.0 } else { [0.9, -0.9][i] }
}

impl Trip {
    fn new(course: &'static Course, from: Pose) -> Self {
        let lanes = [0, 2].map(|lane| Rider { lane, side: lane as f32 - 1.0, ..Rider::default() });
        Self { course, far: 0.0, speed: 0.0, age: 0, riders: lanes, open: Default::default(), lift: Default::default(), from }
    }

    /// `i`의 가닥에서 다음에 막는 것과 그 거리. 종은 창살보다 먼저다.
    pub fn next(&self, i: usize) -> Option<(f32, Snag)> {
        let lane = self.riders[i].lane as usize;
        let left = |s: &&(f32, [bool; 3], Snag)| s.1[lane] && s.0 + if let Snag::Gap(long) = s.2 { long } else { 0.0 } > self.far;
        self.course.snags.iter().filter(left).find(|s| s.2 != Snag::Grille || !self.open[self.course.grille(s.0)][lane / 2]).map(|s| (s.0 - self.far, s.2))
    }

    /// 막힌 가닥에서 옮길 만한 가까운 쪽. 왼쪽이면 -1이다.
    pub fn aside(&self, i: usize) -> i32 {
        let lane = self.riders[i].lane;
        let shut = |lane: i32| !(0..3).contains(&lane) || self.course.snags.iter().any(|s| s.1[lane as usize] && s.2 == Snag::Thorn && (-1.0..15.0).contains(&(s.0 - self.far))) || self.course.broken(self.far + 14.0, lane as usize);
        [-1, 1, -2, 2].into_iter().find(|d| !shut(lane + d)).map_or(1, i32::signum)
    }

    /// 지금 손이 닿는 종의 차례.
    pub fn bell(&self, i: usize) -> Option<usize> {
        let r = &self.riders[i];
        let near = |far: f32| (far - STRIKE[0]..far + STRIKE[1]).contains(&self.far);
        self.course.bells.iter().position(|far| r.lane != 1 && r.lost == 0 && near(*far)).filter(|n| !self.open[*n][1 - r.lane as usize / 2])
    }

    fn view(&self) -> Pose {
        let mut off = BEHIND;
        for &(from, to, wide) in self.course.swings {
            // 비켜서고 돌아오는 데 18m씩 쓴다.
            let part = ((self.far - from) / 18.0).min((to - self.far) / 18.0).clamp(0.0, 1.0);
            off = off.lerp(wide, part * part * (3.0 - 2.0 * part));
        }
        // 굽이에서 눈이 홱 돌지 않게 앞뒤의 방향을 고르게 섞는다.
        let mean = |by: [f32; 5]| (by.map(|d| self.course.way(self.far + d).with_y(0.0)).iter().sum::<Vec3>()).normalize();
        let dir = mean([-8.0, -4.0, 0.0, 4.0, 8.0]);
        let aside = dir.cross(Vec3::Y);
        let eye = self.course.at(self.far, 0.0) + aside * off.x + Vec3::Y * (off.y - self.course.way(self.far).y * off.z * 0.7) - dir * off.z;
        let bend = self.course.way(self.far + 7.0).cross(self.course.way(self.far - 3.0)).y;
        let pose = Pose { eye, target: self.course.at(self.far + 7.0, 0.0) + Vec3::Y * 0.8, lens: 62.0 + (self.speed - 15.0).max(0.0) * 1.2, roll: (bend * 0.35).clamp(-0.16, 0.16) };
        let part = (self.age as f32 / 50.0).min(1.0);
        self.from.lerp(pose, part * part * (3.0 - 2.0 * part))
    }
}

impl World {
    pub fn trip(&self) -> Option<&Trip> {
        self.level.floor.as_ref()?.garden.trip.as_ref()
    }

    /// `foot`에서 레일로 뛰어오른다.
    pub(crate) fn embark(&mut self, course: &'static Course, foot: Vec3) {
        let from = self.cameras[self.players.iter().position(Option::is_some).unwrap_or(0)].pose();
        self.level.floor_mut().garden.trip = Some(Trip::new(course, from));
        self.notify(Event::Cue(4), foot + Vec3::Y);
    }

    /// 레일 위를 함께 나아간다.
    pub(crate) fn step_trip(&mut self) {
        let calm = if self.calm { 0.78 } else { 1.0 };
        let Some(trip) = &mut self.level.floor_mut().garden.trip else { return };
        let course = trip.course;
        trip.age += 1;
        for (lift, open) in trip.lift.iter_mut().flatten().zip(trip.open.iter().flatten()) {
            *lift += (f32::from(u8::from(*open)) - *lift) * 0.12;
        }
        if trip.age < LEAP {
            return;
        }
        let goal = (15.5 - course.way(trip.far).y * 9.0).clamp(12.5, 21.0) * calm;
        trip.speed += (goal - trip.speed).clamp(-9.0 * DT, 8.0 * DT);
        trip.far = (trip.far + trip.speed * DT).min(course.length());
        let (far, age) = (trip.far, trip.age);
        if age % 9 == 0 && let Some(at) = self.players.iter().flatten().find(|p| p.grind.is_some_and(|g| g.on)).map(|p| p.pos - Vec3::Y * RADIUS) {
            self.notify(Event::Cue(5), at);
        }
        if course.lands {
            if far >= course.length() {
                self.disembark();
            }
        } else if far > course.length() - DUSK && self.fade.is_none() {
            // 풀밭으로 들어가는 문으로 나온다. 지난 문은 그대로 열려 있다.
            self.go(Way::Passage(2, 1), Vec3::INFINITY, Vec3::Z);
            self.notify(Event::Cue(9), course.at(far, 0.0) + Vec3::Y);
        }
    }

    /// 레일의 끝에서 달리던 채로 바닥에 내려선다. 놓쳐 떨어지던 사람도 함께 선다.
    fn disembark(&mut self) {
        let Some(trip) = self.level.floor_mut().garden.trip.take() else { return };
        let (course, far) = (trip.course, trip.far);
        for (p, r) in self.players.iter_mut().zip(trip.riders) {
            let Some(p) = p.as_mut().filter(|p| p.grind.is_some()) else { continue };
            p.grind = None;
            p.seat(course.at(far, r.side) + Vec3::Y * (RADIUS + 0.02), course.way(far).with_y(0.0).normalize());
            p.vel = p.facing * 6.0;
        }
        self.notify(Event::Cue(9), course.at(far, 0.0) + Vec3::Y);
    }

    /// 어두워지는 동안에도 달린다.
    pub(crate) fn coast(&mut self) {
        if self.trip().is_some() {
            self.step_trip();
            (0..2).for_each(|i| { self.grind(i, Input::IDLE); });
            self.step_cameras();
        }
    }

    /// 레일에 탄 사람의 한 틱. 타고 있으면 `true`.
    pub(crate) fn grind(&mut self, i: usize, input: Input) -> bool {
        let solo = self.solo();
        let mate = !self.absent(1 - i) && self.trip().is_some_and(|t| self.players[1 - i].as_ref().is_some_and(|p| p.active()) && t.riders[1 - i].lost == 0);
        let beside = self.trip().is_some_and(|t| self.players[1 - i].is_some() && t.riders[0].lane == t.riders[1].lane);
        let Some(Trip { course, far, open, riders, .. }) = self.level.floor.as_mut().and_then(|f| f.garden.trip.as_mut()) else { return false };
        let (Some(p), r) = (&mut self.players[i], &mut riders[i]) else { return false };
        let (course, far, before) = (*course, *far + ahead(i, solo), std::mem::replace(&mut r.held, input));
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
        let mut spun = 0.0;
        if r.lost > 0 {
            r.lost -= 1;
            r.up -= FALL * DT;
            r.high += r.up * DT;
            if r.lost == 0 {
                (r.high, r.up, r.grace) = (3.0, 0.0, GRACE);
                p.pos = course.at(far, r.side) + Vec3::Y * (RADIUS + r.high);
                p.prev_pos = p.pos;
            }
        } else {
            let low = input.roll || input.stick.y < -0.5;
            let stands = r.high <= 0.0;
            let to = (r.lane + turn).clamp(0, 2);
            if to != r.lane {
                (r.lane, r.swap) = (to, SWAP);
                // 숙인 채로는 돌지 않고 미끄러져 넘어간다. 도는 중에 또 누르면 남은 바퀴에 더한다.
                if !low {
                    r.flip += turn as f32;
                    if stands {
                        let time = SWAP as f32 * DT;
                        r.hover[1] = TUCK * time / 2.0 - r.hover[0] / time;
                    }
                    cue = Some(6);
                }
            }
            spun = r.flip;
            // 뜰에 내려서기 전에는 같은 가닥에 탄 둘이 양옆으로 비켜, 겹치지 않고 나란히 선다.
            let apart = if course.lands && beside { ((far - course.length()) / BERTH + 1.0).clamp(0.0, 1.0) * [-0.32, 0.32][i] } else { 0.0 };
            let off = r.lane as f32 - 1.0 + apart - r.side;
            if r.swap > 0 {
                // 넘어가는 것은 앞에서 빠르고, 도는 것은 고르다.
                r.side += off * (2.0 / r.swap as f32).min(1.0);
                r.flip -= r.flip / r.swap as f32;
                r.swap -= 1;
            } else {
                r.side += off;
            }
            let hung = r.hover[0] > 0.0 || r.hover[1] > 0.0;
            if hung {
                r.hover[1] -= TUCK * DT;
                r.hover[0] += r.hover[1] * DT;
                if r.hover[0] <= 0.0 || r.swap == 0 {
                    r.hover = [0.0; 2];
                    cue = Some(12);
                }
            }
            r.jump = if press(|i| i.jump) { BUFFER } else { r.jump.saturating_sub(1) };
            if stands && r.jump > 0 {
                // 도는 중에 뛰면 뜬 데서 이어 뛴다.
                (r.up, r.jump, r.high, r.hover) = (HOP, 0, r.hover[0], [0.0; 2]);
                cue = Some(6);
            }
            // 떠서 숙이면 얼른 내려온다.
            r.up -= FALL * if low && !stands && r.up < HOP * 0.6 { 2.4 } else { 1.0 } * DT;
            r.high += r.up * DT;
            if r.high <= 0.0 {
                (r.high, r.up) = (0.0, 0.0);
                cue = cue.or((!stands).then_some(12));
                if !stands && r.flip != 0.0 {
                    // 다 돌기 전에 레일에 닿으면 튀어 올라 마저 돈다.
                    r.hover[1] = TUCK * r.swap as f32 * DT / 2.0;
                }
            }
            r.duck = low && r.high < 0.6;
            let lane = (r.side.round() + 1.0) as usize;
            if press(|i| i.attack || i.spell)
                && let Some(n) = course.bells.iter().position(|b| (b - STRIKE[0]..b + STRIKE[1]).contains(&far)).filter(|_| lane != 1)
            {
                // 짝이 없거나 놓친 동안에는 하나로 둘 다 열린다.
                open[n][1 - lane / 2] = true;
                open[n][lane / 2] |= !mate;
                cue = Some(7);
            }
            let hit = course.snags.iter().any(|(from, lanes, snag)| lanes[lane] && match snag {
                Snag::Gap(long) => r.high <= 0.0 && r.hover[0] <= 0.0 && (from + MERCY..from + long - MERCY).contains(&far),
                Snag::Thorn => (far - from).abs() < 0.7,
                Snag::Beam => (far - from).abs() < 0.5 && !r.duck,
                Snag::Grille => (far - from).abs() < 0.4 && !open[course.grille(*from)][lane / 2],
            });
            if hit && r.grace == 0 && ready {
                (r.lost, r.up, r.duck) = (LOST, 5.0, false);
                (r.high, r.hover, r.flip, spun) = (r.high + r.hover[0], [0.0; 2], 0.0, 0.0);
                r.slips += 1;
                cue = Some(8);
            }
        }
        let rail = course.at(far, r.side) + Vec3::Y * (RADIUS + r.high + r.hover[0]);
        let part = (r.age as f32 / LEAP as f32).min(1.0);
        p.pos = if part < 1.0 { r.from.lerp(rail, part) + Vec3::Y * 2.6 * 4.0 * part * (1.0 - part) } else { rail };
        p.vel = (p.pos - p.prev_pos) / DT;
        p.facing = course.way(far).with_y(0.0).normalize();
        let on = part >= 1.0 && r.high <= 0.0 && r.hover == [0.0; 2] && r.lost == 0;
        p.grind = Some(crate::Grind { on, duck: r.duck, lean: (r.lane as f32 - 1.0 - r.side).clamp(-1.0, 1.0), flip: [spun, r.flip] });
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

/// 활주로 곁에 섰는지. 풀밭에 가 본 적이 없으면 꼭대기의 문도 활주로다.
pub(super) fn beside(w: &World, p: Vec3) -> Option<Stand> {
    let near = |(at, wide): (Vec3, f32)| (p - at).with_y(0.0).length() < wide && (p.y - at.y).abs() < 3.0;
    let door = (tree::LEAVE.0 + Vec3::X * SPANS[1][0], DOOR_REACH);
    (w.level.group_on(TREE, w.tick) && (near(PLATFORM) || untried(w) && near(door))).then_some(Stand::Rail)
}

/// 아직 풀밭에 가 보지 않았는지.
pub(super) fn untried(w: &World) -> bool {
    w.level.floor.as_ref().is_some_and(|f| f.visited.get(2) == Some(&false))
}

/// 앞을 보고 타는 사람. 화면에 보이는 것만 쓴다.
pub(crate) fn pilot(w: &World, i: usize) -> Input {
    let (Some(t), Some(p)) = (w.trip(), &w.players[i]) else { return Input::IDLE };
    let r = &t.riders[i];
    if t.far < 5.0 {
        return Input::IDLE;
    }
    let mut input = Input { attack: t.bell(i).is_some() && !p.held.attack, ..Input::IDLE };
    let far = t.far + ahead(i, w.solo());
    let shut = |lane: usize, reach: f32| t.course.snags.iter().any(|(from, lanes, snag)| {
        let ahead = from - far;
        lanes[lane] && match snag { Snag::Thorn => (-1.0..reach).contains(&ahead), Snag::Gap(long) => *long > 20.0 && ahead < reach && ahead > -long, _ => false }
    });
    let want = |lane: i32, reach: f32| (0..3).contains(&lane) && !shut(lane as usize, reach);
    // 가운데가 길게 끊기기 전에 저마다의 쪽으로 갈라선다.
    let split = t.course.snags.iter().any(|(from, _, snag)| matches!(snag, Snag::Gap(long) if *long > 20.0) && (0.0..17.0).contains(&(from - far)));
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
    input.roll = t.course.snags.iter().any(|s| s.2 == Snag::Beam && s.1[r.lane as usize] && (-1.5..4.0).contains(&(s.0 - far)));
    input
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
        w.level.switches.iter_mut().filter(|s| (TREE..TREE + 20).contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        players.iter().for_each(|&i| w.join(i));
        // 나무의 가지와 덮개가 제자리에 갈 때까지 기다린다.
        (0..240).for_each(|_| w.step([Input::IDLE; 2]));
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

    /// 너새의 용마루에서 떠난다. 레일의 규칙은 거기에서도 같다.
    fn ridge(players: &[usize]) -> World {
        let mut w = crate::roof::tests::wake(players[0], 13, 0.0, false);
        players[1..].iter().for_each(|&i| w.join(i));
        while w.trip().is_none() {
            assert!(w.time() < 60 * 30);
            w.step([Input { stick: glam::Vec2::Y, ..Input::IDLE }; 2]);
        }
        w
    }

    /// 혼자여도 둘이어도 한 번도 놓치지 않고 탈 수 있고, 아무것도 하지 않아도 끝에 닿는다. 능력을 하나도 배우지 않은 채다.
    #[test]
    fn the_ride_can_be_cleared_alone_and_together() {
        for (players, idle) in [(&[0][..], false), (&[1], false), (&[0, 1], false), (&[0], true), (&[0, 1], true)] {
            let mut w = go(players);
            assert!(!w.can(Skill::Beast));
            let mut slips = [0; 2];
            while let Some(t) = w.trip().filter(|_| w.fade.is_none()) {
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
            // 어두워지는 동안에도 멈추지 않고 달려 풀밭의 문으로 나온다.
            while let Some(far) = w.trip().map(|t| t.far) {
                w.step([Input::IDLE; 2]);
                assert!(w.trip().is_none_or(|t| t.far > far || far >= COURSE.length()));
            }
            (0..400).for_each(|_| w.step([Input::IDLE; 2]));
            let door = w.level.floor.as_ref().unwrap().passages[2].ends[1].0;
            for p in w.players.iter().flatten() {
                assert!(p.active() && p.ground.is_some() && p.grind.is_none() && p.pos.distance(door) < 4.0, "{}", p.pos);
            }
            assert!(w.fade.is_none() && w.level.floor.as_ref().unwrap().passages[2].used);
            assert!(w.falls == 0 && w.faints == 0);
        }
    }

    /// 옆 가닥으로는 공중제비를 한 바퀴 돌아 넘어가 다시 레일을 탄다. 숙인 채로는 돌지 않는다.
    #[test]
    fn a_rider_flips_to_the_next_rail() {
        for low in [false, true] {
            let mut w = ridge(&[0]);
            (0..LEAP + 6).for_each(|_| w.step([Input { roll: low, ..Input::IDLE }, Input::IDLE]));
            let was = w.trip().unwrap().riders[0].lane;
            let by = if was == 2 { -1 } else { 1 };
            let (mut top, mut spun) = (0.0f32, 0.0);
            for _ in 0..SWAP + 2 {
                w.step([Input { stick: glam::Vec2::X * by as f32, roll: low, ..Input::IDLE }, Input::IDLE]);
                let g = w.players[0].as_ref().unwrap().grind.unwrap();
                spun += g.flip[0] - g.flip[1];
                top = top.max(w.trip().unwrap().riders[0].hover[0]);
            }
            let (r, g) = (w.trip().unwrap().riders[0], w.players[0].as_ref().unwrap().grind.unwrap());
            assert!(r.lane == was + by && (r.side - r.lane as f32 + 1.0).abs() < 1e-3 && g.on && g.flip == [0.0; 2]);
            assert!(if low { spun == 0.0 && top == 0.0 } else { (spun - by as f32).abs() < 1e-3 && (0.5..0.9).contains(&top) }, "{low} {spun} {top}");
        }
    }

    /// 종은 건너편을 연다. 둘이 한쪽에만 몰리면 창살에 걸리고, 혼자면 하나로 둘 다 열린다.
    #[test]
    fn a_bell_opens_the_other_rail() {
        for (players, own) in [(&[0][..], true), (&[0, 1], false)] {
            let mut w = ridge(players);
            while w.trip().unwrap().far < w.trip().unwrap().course.bells[0] - 1.0 {
                w.step([pilot(&w, 0), pilot(&w, 1)]);
                w.level.floor_mut().garden.trip.as_mut().unwrap().open = Default::default();
                // 이 층에서 오래 손을 놓은 짝은 없는 것으로 친다. 여기서는 함께 타고 있다.
                (0..2).for_each(|i| w.stays(i));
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
        w.level.floor_mut().visited[2] = true;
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

    /// 나무를 막 오른 사람에게는 꼭대기의 문이 곧 활주로라 누구나 한 번은 탄다. 풀밭에 다녀온 뒤에는 앞마당으로 나가는 문이다. 나무를 마치기 전에는 어느 쪽도 떠나지 않는다.
    #[test]
    fn the_first_way_out_of_the_tree_is_the_ride() {
        let door = tree::LEAVE.0 + Vec3::new(SPANS[1][0], 0.0, 1.2);
        for (done, visited, rides, leaves) in [(true, false, true, false), (true, true, false, true), (false, false, false, false)] {
            let mut w = world(&[0, 1]);
            w.level.floor_mut().visited[2] = visited;
            w.level.switches.iter_mut().filter(|s| s.group == TREE && !done).for_each(|s| s.on_until = 0);
            put(&mut w, door);
            w.step([Input { special: true, ..Input::IDLE }, Input::IDLE]);
            assert_eq!((w.trip().is_some(), w.fade.is_some()), (rides, leaves), "{done} {visited}");
        }
    }

    /// 레일은 방의 벽과 단에 닿지 않고, 화면은 늘 탄 사람을 보며 튀지 않는다. 사이가 넉넉해 앞의 것을 보고 답할 틈이 있다.
    #[test]
    fn the_track_is_clear_and_in_sight() {
        let mut w = go(&[0, 1]);
        println!("길이 {:.0}", COURSE.length());
        let bad: Vec<_> = (0..(COURSE.length() * 2.0) as u32).map(|n| n as f32 / 2.0).filter(|far| *far > 8.0).flat_map(|far| [-1.0, 0.0, 1.0].map(|side| (far, COURSE.at(far, side) + Vec3::Y * 1.2))).filter_map(|(far, spot)| {
            let b = w.level.blocks.iter().find(|b| b.solid() && b.look != Look::Unseen && b.push_out(spot, 1.1).is_some())?;
            Some(format!("{far} {spot:.1} {:?} {}", b.look, b.center))
        }).collect();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(SNAGS.last().unwrap().0 < COURSE.length() - 26.0, "{}", COURSE.length());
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
        while let Some(t) = w.trip().filter(|_| w.fade.is_none()) {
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
        let mut w = ridge(&[0, 1]);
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
