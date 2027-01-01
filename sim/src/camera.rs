//! 카메라. 구역마다 화면을 정한다. 두 사람이 한 화면을 보는지 나눠 보는지는 방마다 정해져 있다. 구역이 없는 층은 늘 뒤에서 따라간다.
//! 화면의 종류와 구역에 적는 법은 `docs/ABILITIES.md` 8장에 있다.

use glam::{Quat, Vec2, Vec3};

use crate::boss::PropKind;
use crate::arena::Shape;
use crate::castle::{Floor, Place};
use crate::level::{Block, Level, Look};
use crate::{DT, Player, World};

/// 화면이 바뀔 때 섞는 틱. 방향이 도는 만큼(라디안)과 눈이 옮기는 만큼(m) 길어진다.
const BLEND: [f32; 3] = [30.0, 25.0, 0.4];
const BLEND_MOST: f32 = 90.0;
/// 흔들림이 적은 설정에서 섞는 시간에 곱한다.
const CALM: f32 = 1.5;
/// 달리는 쪽을 앞서 비추는 초와 거리. 가까운 화면에서는 몸이 밀려나지 않게 물러난 거리에 비례해 줄인다.
const LEAD_TIME: f32 = 0.5;
const LEAD: f32 = 6.0;
const LEAD_PART: f32 = 0.43;
/// 평범한 점프에서 내려올 때보다 빨리 떨어질 때만 아래를 비춘다.
const DROP_SPEED: f32 = 14.0;
/// 가려진 카메라가 벽에서 띄우는 틈과, 그래도 몸에서 떨어지는 거리. 이보다 좁으면 벽을 비워 보인다.
const NEAREST: f32 = 2.8;
const CLEARANCE: f32 = 0.6;
/// 길을 따르는 눈이 천장 밑으로 떨어지는 거리.
const UNDER_LID: f32 = 0.35;
/// 등 뒤에서 보는 화면의 거리(m). 구역에 적은 거리에 비례해 줄이되 이 안에 둔다. 내려다보는 방은 끝의 거리까지 물러난다.
const CLOSE: [f32; 3] = [4.8, 6.2, 9.0];
const CLOSER: f32 = 0.48;
/// 옆에서 보는 방의 거리에 곱한다.
const SIDE: f32 = 0.72;
/// 등 뒤에서 내려다보는 가장 가파른 각도(라디안). 위에서 보던 방도 여기까지 눕힌다.
const STEEP: f32 = 0.92;
/// 둘러보며 눈이 오르내리는 끝(라디안). 옆에서 보는 방에서는 좌우로도 이만큼까지, 길을 따라 등 뒤에 설 때까지만 돌린다.
const PITCH: [f32; 2] = [-0.3, 1.3];
const PEEK: f32 = 1.45;
/// 이만큼(라디안) 돌려야 둘러본 것으로 친다. 옆에서 보는 방에서는 앞의 각을 넘으면 등 뒤로 들어오고, 뒤의 각을 넘으면 스틱의 앞이 길을 따른다.
const NUDGE: f32 = 0.06;
const ASKEW: [f32; 2] = [0.35, 0.8];
/// 싸우는 동안 둘러보기를 멈추고 이만큼(틱) 지나면 다시 보스를 향한다.
const BACK_TO_FOE: u32 = 90;
/// 함께 싸우는 화면에서 사람과 보스의 둘레에 남기는 틈(m)과, 가장 가까운 거리, 보스를 담으려고 가운데에서 내다보는 거리.
const AROUND: f32 = 3.0;
const TOGETHER: f32 = 15.0;
const REACH: f32 = 24.0;
/// 함께 싸우는 화면이 한 틱에 옮기고 물러나는 가장 먼 거리(m).
const GLIDE: f32 = 0.8;
/// 처진 매듭을 담으러 가는 빠르기(1/초).
const SETTLE: f32 = 7.0;
/// 다른 매듭이 이만큼(m) 더 가까워야 그리로 옮겨 간다. 두 매듭 사이에서 비켜 다녀도 화면이 오가지 않는다.
const TIED: f32 = 6.0;
/// 다가가고 물러나는 데 앞으로 갈 자리들(초)을 함께 본다. 잠깐 지나는 문틀에는 다가가지 않고, 모퉁이에는 미리 다가간다.
const SOON: [f32; 5] = [0.0, 0.2, 0.4, 0.65, 0.9];
/// 벽 때문에 한 틱에 다가가고 물러나는 거리.
const PULL: [f32; 2] = [0.4, 0.15];
/// 눈을 옆벽에서 이만큼 띄운다. 벽에 붙어 걸어도 화면의 반이 벽이 되지 않는다.
const ASIDE: f32 = 3.0;
/// 이만큼 물러설 수 없으면 눈을 이 각도(라디안)까지 들어 벽 앞에서 내려다본다.
const ROOM: f32 = 4.0;
const RAISED: f32 = 1.3;
/// 이보다 얇고 좁은 발판은 카메라를 밀지 않는다. 머리 위의 화분이 화면을 코앞까지 당기면 내려설 곳이 안 보인다.
const THIN: f32 = 0.8;
const NARROW: f32 = 3.2;
/// 옆에서 보는 방의 끝에서는 화면의 이만큼까지 방 안쪽으로 고개를 돌린다. 눈은 그대로라 갱의 벽이 사람을 가리지 않는다.
const INWARD: f32 = 0.4;
/// 굽은 길의 모퉁이를 앞뒤로 이만큼에 걸쳐 돈다.
const CORNER: f32 = 6.0;
/// `Way::Road`에서 이만큼 앞의 점을 겨눈다. 짧으면 화면이 흔들리고 길면 모퉁이를 질러 간다.
const PURSUE: f32 = 4.0;
/// 겨눈 점이 길을 따라 이보다 가까우면 그만큼 더 앞을 본다.
const AHEAD: f32 = 3.0;
/// `Way::Road`에서 가까운 자리를 찾을 때 머리 위의 길까지 높이의 차이에 곱한다. 뛰어올라도 위를 지나는 길로 옮겨 붙지 않는다.
const STOREY: f32 = 6.0;
/// `Way::Stairs`에서 보는 쪽과 길이 이보다 덜 나란하면(코사인) 가로질러 든 것으로 본다.
const ACROSS: f32 = 0.4;
/// `Way::Stairs`의 어느 길에서도 이만큼(m) 떨어지면 보던 쪽을 지킨다. 너른 마당에서도, 계단 옆에서 뛰어도 화면이 이 길 저 길로 돌지 않는다.
const STRAY: f32 = 4.5;
/// 뛰어오른 몸이 옆의 높은 계단으로 옮겨 가지 않게, `Way::Stairs`에서는 길 위로 뜬 높이를 조금만 친다.
const HOP: f32 = 0.3;
/// 길을 벗어나 방향이 갑자기 바뀌어도 한 틱에 이만큼(라디안)만 돈다.
const TURN: f32 = 0.08;
/// 보스 쪽으로 도는 정도. 옆으로 이만큼(m) 떨어질 때까지, 앞으로 이만큼 있는 셈으로 친다. 순간 이동을 해도 천천히 돈다.
const FOE: [f32; 2] = [12.0, 8.0];
const FOE_TURN: [f32; 2] = [0.04, 0.016];
/// 둥근 무대에서 가운데보다 보스를 보는 정도.
const HUB_LEAN: f32 = 0.6;
/// 너새의 무대에서 그만큼. 그물에 걸린 사람이 너새의 몸에 가리지 않는 값이다.
const NEST_LEAN: f32 = 0.75;
/// 긴 홀에서 보스가 이만큼(m) 뒤로 가야 돌아보고, 옆으로는 앞의 거리(m)에 견주어 이만큼까지만 튼다. 눈이 옆벽을 넘지 않게 한다.
const HALL: [f32; 3] = [4.0, 12.0, 4.0];
/// 긴 홀에서 눈을 옆벽에서 이만큼(m) 띄운다. 벽을 따라 싸워도 화면의 한쪽이 벽으로 차지 않는다.
const OFF_WALL: f32 = 4.0;
/// 미끄러지는 화면에서 사람을 두는 가운데의 넓이. 이 밖으로 나가려 하면 그만큼만 고개를 돌린다.
const SAFE: f32 = 0.7;
/// 미끄러지는 화면의 방향이 도중에 스틱의 방향에서 벗어나도 되는 끝(라디안).
const SWAY: f32 = 0.61;
/// 함께 보는 구역을 이만큼(m) 벗어나야 화면을 다시 나눈다. 경계에서 오락가락하지 않는다.
const APART: f32 = 6.0;
/// 이 안에 적이 있으면 놀이 중에 다른 곳을 비추지 않는다.
const DANGER: f32 = 12.0;
/// 처음 들어선 방을 멀리서 보여 주는 틱. 움직이면 짧은 쪽에서 그친다.
const REVEAL: [u32; 2] = [30, 110];
/// 너새의 지붕은 종루에서 마을 전체를 훑으며 천천히 내려온다.
const DESCENT: [u32; 2] = [30, 260];
/// 이보다 기울이면 스틱을 잡고 있는 것으로 본다.
const TILT: f32 = 0.3;
/// 화면이 바뀐 뒤 스틱을 이만큼(라디안) 돌리면 새 화면을 따른다.
const GRIP: f32 = 0.6;
/// 보통 화면의 세로 시야(도).
pub const LENS: f32 = 55.0;

/// 거인을 담으려고 그를 두는 화면의 가운데 넓이와, 옆으로 도는 가장 큰 각, 머리끝을 가운데에서 이만큼 위에 두려고 드는 가장 큰 각(라디안).
const GIANT: [f32; 4] = [0.42, 0.9, 0.32, 0.34];

/// 화면을 옆으로 기울이는 가장 큰 각도(라디안)와, 한 틱에 기우는 비율.
const BANK: f32 = 0.21;
const BANKING: f32 = 0.08;

/// 눈과 바라보는 곳과 세로 시야(도). `roll`(라디안)만큼 화면의 위가 오른쪽으로 눕는다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose {
    pub eye: Vec3,
    pub target: Vec3,
    pub lens: f32,
    pub roll: f32,
}

impl Pose {
    pub const fn new(eye: Vec3, target: Vec3) -> Self {
        Self { eye, target, lens: LENS, roll: 0.0 }
    }

    pub fn lerp(self, to: Pose, t: f32) -> Pose {
        Pose { eye: self.eye.lerp(to.eye, t), target: self.target.lerp(to.target, t), lens: self.lens + (to.lens - self.lens) * t, roll: self.roll + (to.roll - self.roll) * t }
    }

    /// 화면의 위쪽.
    pub fn up(self) -> Vec3 {
        if self.roll == 0.0 { Vec3::Y } else { Quat::from_axis_angle((self.target - self.eye).normalize(), self.roll) * Vec3::Y }
    }

    /// `who`가 화면의 가장자리에서 떨어져 담기는지.
    pub(crate) fn frames(self, who: Vec3) -> bool {
        self.hold(who, 16.0 / 9.0).target.distance(self.target) < 0.01
    }

    /// 화면이 향하는 수평 방향.
    fn flat(self) -> Vec3 {
        (self.target - self.eye).with_y(0.0).normalize_or(Vec3::NEG_Z)
    }

    /// 눈과 바라보는 곳에 같은 일을 한다.
    fn map(self, f: impl Fn(Vec3) -> Vec3) -> Pose {
        Pose { eye: f(self.eye), target: f(self.target), ..self }
    }

    /// `who`가 화면의 가운데 `SAFE` 안에 들어올 만큼만 제자리에서 고개를 돌린다. `wide`는 화면의 가로세로 비율이다.
    fn hold(self, who: Vec3, wide: f32) -> Pose {
        let (look, to) = (self.target - self.eye, who - self.eye);
        let half = (self.lens / 2.0).to_radians().tan() * SAFE;
        let over = |by: f32, most: f32| by - by.clamp(-most, most);
        let rise = |v: Vec3| v.y.atan2(v.with_y(0.0).length());
        let flat = self.flat();
        let yaw = over(turn(flat, to.with_y(0.0).normalize_or(flat)), (half * wide).atan());
        let (up, out) = (rise(look) + over(rise(to) - rise(look), half.atan())).sin_cos();
        Pose { target: self.eye + (Quat::from_rotation_y(yaw) * flat * out + Vec3::Y * up) * look.length(), ..self }
    }
}

/// 몸에서 잰 눈과 바라보는 곳. 눈은 뒤 `back`, 위 `up`에 있고 앞 `ahead`, 위 `aim`을 본다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shot {
    pub back: f32,
    pub up: f32,
    pub ahead: f32,
    pub aim: f32,
    pub lens: f32,
    /// 벽에 가리면 다가간다. 아니면 벽을 뚫어 보인다.
    pub solid: bool,
}

impl Shot {
    /// 눈이 몸을 내려다보는 각도(라디안).
    fn pitch(self) -> f32 {
        self.up.atan2(self.back)
    }

    /// 같은 방향을 등 뒤 가까이에서. 마주 보는 화면과 떨어지는 몸을 내려다보는 화면은 앞이 보여야 하므로 그대로 둔다.
    fn close(self) -> Self {
        if self.ahead < 0.0 || self.aim < -4.0 || self.back <= 0.0 {
            return self;
        }
        // 벽에 가리면 다가가는 화면이 가파른 것은 등 뒤의 문을 넘겨 보려는 것이라 눕히지 않는다.
        let (far, pitch) = (self.back.hypot(self.up), if self.solid { self.pitch() } else { self.pitch().min(STEEP) });
        // 가파르게 볼수록 앞이 덜 보이므로 더 물러난다.
        let most = CLOSE[1] + (CLOSE[2] - CLOSE[1]) * (pitch / STEEP).min(1.0).powi(2);
        let near = (far * CLOSER).clamp(CLOSE[0], most);
        let part = near / far;
        Self { back: near * pitch.cos(), up: near * pitch.sin(), ahead: self.ahead * part, aim: (self.aim * part).max(0.9), lens: self.lens.max(60.0), solid: true }
    }
}

/// 멀찍이 뒤에서.
pub const FOLLOW: Shot = Shot { back: 14.0, up: 5.0, ahead: 5.0, aim: 0.5, lens: LENS, solid: true };
/// 바로 뒤에서. 길을 따라 다닐 때의 보통 화면이다.
pub const BEHIND: Shot = Shot { back: 9.5, up: 4.2, ahead: 6.0, aim: 0.8, lens: 60.0, solid: true };
/// 앞에서. 뒤쫓는 것이 몸 뒤로 보이고, 달려올 바닥이 몸과 눈 사이에 보인다.
pub const FRONT: Shot = Shot { back: 15.0, up: 7.0, ahead: -3.0, aim: 0.5, lens: 60.0, solid: true };
/// 26m 위에서 12도 기울여.
pub const TOP: Shot = Shot { back: 5.4057, up: 25.4318, ahead: 0.0, aim: 0.0, lens: LENS, solid: false };
/// 비스듬히 내려다보며. 멀고 좁은 렌즈라 지도처럼 납작하다.
pub const TILTED: Shot = Shot { back: 17.0, up: 21.0, ahead: 0.0, aim: 0.0, lens: 42.0, solid: false };
/// 낮은 데서 올려다보며.
pub const CLIMB: Shot = Shot { back: 10.0, up: 1.2, ahead: 2.0, aim: 5.0, lens: 65.0, solid: true };
/// 떨어지는 몸을 위에서 내려다보며.
pub const FALL: Shot = Shot { back: 5.0, up: 13.0, ahead: 1.0, aim: -6.0, lens: 65.0, solid: true };
/// 축을 도는 화면.
pub const ORBIT: Shot = Shot { back: 12.0, up: 6.0, ahead: 2.0, aim: 0.5, lens: LENS, solid: true };
/// 단면.
pub const SECTION: Shot = Shot { back: 18.0, up: 2.5, ahead: 0.0, aim: 1.5, lens: LENS, solid: false };
/// 시험 코스.
const STAGE: Shot = Shot { back: 10.0, up: 6.0, ahead: 5.0, aim: 0.5, lens: LENS, solid: false };

/// 보스 무대의 화면. 보스마다 읽어야 하는 것이 다르다.
fn duel(place: Place) -> Shot {
    let shot = Shot { back: 12.5, up: 6.0, ahead: 5.0, aim: 1.8, lens: 60.0, solid: false };
    match place {
        // 넓은 언덕의 건너편과 굽은 길, 높이 나는 몸이 함께 보이게 물러선다.
        Place::Garden => Shot { back: 14.5, up: 8.0, ahead: 6.0, aim: 1.6, lens: 64.0, ..shot },
        // 도는 고리와 길게 뻗는 바늘을 지도처럼 높은 데서 내려다본다.
        Place::Clock => Shot { back: 14.0, up: 14.5, ahead: 4.5, aim: 0.0, lens: 58.0, ..shot },
        // 빛줄기와 바닥의 꽃이 어디로 뻗는지 내려다본다.
        Place::Crystal | Place::Glass => Shot { up: 8.5, aim: 0.0, ..shot },
        // 걸어 다니는 몸이라 높이 뜬 도둑보다 가까이서 본다.
        Place::Keep => Shot { back: 13.5, up: 7.4, ahead: 6.0, lens: 65.0, ..shot },
        // 도는 섬의 바람기둥과 꽃무늬 뜰의 건너편까지 멀찍이 본다.
        Place::Heart | Place::Throne | Place::Steeple => Shot { back: 16.0, up: 8.0, ahead: 6.0, lens: 66.0, ..shot },
        // 너새의 손과 거기서 늘어진 줄이 위쪽 상태판 밑으로 내려오게 몸보다 위를 비추고, 돌단에 가리지 않게 내려다본다. 둘을 함께 담을 때 적은 높이를 지키는 것은 `ahead`가 0보다 작은 화면뿐이다.
        // 당목도 크고 무거운 몸이 옆모습으로 서야 하므로 같은 화면이다. 짝이 밟을 사슬 발판이 매듭의 자리에 든다.
        Place::Roof | Place::Belfry => Shot { back: 13.2, up: 9.0, ahead: -0.1, aim: 2.5, lens: 66.0, ..shot },
        _ => shot,
    }
}

/// 싸우는 동안 보스와 사람을, 떠 있으면 매듭이나 발판까지 한 화면에 담는 층.
fn embraced(place: Place) -> bool {
    matches!(place, Place::Roof | Place::Belfry)
}

/// 흔들림이 적은 설정에서 너새와 당목의 무대를 보는 화면. 돌지 않아도 손과 처진 줄과 바람기둥이 옆모습으로 보이게 다른 둥근 무대보다 눕힌다.
const NEST: Shot = Shot { back: 20.0, up: 13.7, ahead: -0.1, aim: 2.0, lens: LENS, solid: false };

/// 화면이 향하는 쪽. 스틱을 위로 기울이면 가는 쪽이다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Line(Vec3),
    /// 꺾인 길을 따라. 남는 자리는 마지막 점으로 채운다.
    // shortcut: 여덟 점까지다, 더 긴 길은 구역을 나눈다
    Path([Vec3; 8]),
    /// 길고 굽은 길. 조금 앞의 점을 향하므로 옆으로 밀린 몸도 길로 돌아온다. 곧게 선 마디는 벽을 타고 오르는 데다.
    Road(&'static [Vec3]),
    /// 두 쪽으로 다니는 굽은 길 여럿. 길마다 오르는 차례와 내려오는 차례로 적는다. 가장 가까운 길을, 지금 보는 쪽과 가까운 차례로 따른다.
    Stairs(&'static [[Vec<Vec3>; 2]]),
    /// `axis`를 지나는 세로축을 향한다. `turn`(라디안)만큼 돌려, π/2면 위에서 보아 시계 방향으로, -π/2면 그 반대로 도는 사람의 뒤에 선다.
    Round { axis: Vec3, turn: f32 },
    /// 보스가 있는 쪽. 무대의 뒤를 등지고 서서 옆으로만 돌므로, 보스가 몸을 넘어가도 뒤집히지 않는다.
    Foe(Vec3),
    /// 둥근 무대의 이 점. 언덕의 가운데와 보스 사이에 두면 무대의 둘레를 돌면서도 보스를 놓치지 않는다.
    Hub(Vec3),
    /// 동서로 긴 홀을 따라 이 보스가 있는 쪽.
    Hall(Vec3),
}

impl Way {
    /// `p`에 선 사람의 방향. 정할 수 없는 자리에서는 `now`를 지킨다.
    pub(crate) fn dir(self, p: Vec3, now: Vec3) -> Vec3 {
        match self {
            Way::Line(dir) => dir,
            Way::Path(points) => {
                let legs = || points.windows(2).map(|w| (w[0], w[1] - w[0]));
                let (mut near, mut from) = ((f32::INFINITY, 0.0), 0.0);
                for (at, leg) in legs() {
                    let part = ((p - at).dot(leg) / leg.length_squared().max(1e-6)).clamp(0.0, 1.0);
                    let gap = p.distance_squared(at + leg * part);
                    if gap < near.0 {
                        near = (gap, from + leg.length() * part);
                    }
                    from += leg.length();
                }
                let spot = |mut s: f32| {
                    for (at, leg) in legs() {
                        if s <= leg.length() {
                            return at + leg.normalize_or_zero() * s.max(0.0);
                        }
                        s -= leg.length();
                    }
                    points[7]
                };
                (spot(near.1 + CORNER) - spot(near.1 - CORNER)).with_y(0.0).try_normalize().unwrap_or(now)
            }
            Way::Road(points) => {
                let (leg, mut at) = nearest(points, p);
                let mut left = PURSUE;
                // 내리막 위로 뛴 몸은 겨눈 점을 앞지르기도 한다. 그래도 길이 가는 쪽을 본다.
                let face = |to: Vec3, leg: Vec3| {
                    let (to, leg) = ((to - p).with_y(0.0), leg.with_y(0.0).normalize_or_zero());
                    (to + leg * (AHEAD - to.dot(leg)).max(0.0)).try_normalize().unwrap_or(now)
                };
                for &next in &points[leg + 1..] {
                    let step = (next - at).with_y(0.0).length();
                    if step >= left {
                        return face(at.lerp(next, left / step), next - at);
                    }
                    (left, at) = (left - step, next);
                }
                let last = points[points.len() - 1] - points[points.len() - 2];
                face(at + last.with_y(0.0).normalize_or_zero() * left, last)
            }
            Way::Stairs(lines) => {
                let Some((line, leg, at)) = on(lines, p) else { return now };
                let up = &line[0];
                let along = (up[leg + 1] - up[leg]).with_y(0.0).normalize_or_zero().dot(now);
                // 길을 가로질러 들어선 사람은 남은 길이 긴 쪽을 본다.
                let back = if along.abs() < ACROSS { p.distance(up[0]) > p.distance(up[up.len() - 1]) } else { along < 0.0 };
                Way::Road(&line[usize::from(back)]).dir(p.with_y(at.y), now)
            }
            Way::Round { axis, turn } => {
                let way = (axis - p).with_y(0.0);
                if way.length() < 1.0 { now } else { Quat::from_rotation_y(turn) * way.normalize() }
            }
            Way::Hub(at) => (at - p).with_y(0.0).try_normalize().unwrap_or(now),
            Way::Hall(foe) => {
                let to = foe - p;
                let ahead = if to.x.abs() < HALL[0] { now.x } else { to.x };
                Vec3::new(HALL[1].copysign(ahead), 0.0, to.z.clamp(-HALL[2], HALL[2])).normalize()
            }
            Way::Foe(foe) => Vec3::new((foe.x - p.x).clamp(-FOE[0], FOE[0]), 0.0, -FOE[1]).normalize(),
        }
    }
}

/// `Way::Stairs`의 길 가운데 `p`가 다니는 것과 그 마디와 그 위의 점.
fn on(lines: &[[Vec<Vec3>; 2]], p: Vec3) -> Option<(&[Vec<Vec3>; 2], usize, Vec3)> {
    let near = lines.iter().map(|line| { let (leg, at) = closest(&line[0], p, HOP); (line, leg, at) });
    near.min_by(|a, b| apart(p, a.2, HOP).total_cmp(&apart(p, b.2, HOP))).filter(|n| apart(p, n.2, HOP) < STRAY * STRAY)
}

/// 꺾은 길에서 `p`에 가장 가까운 마디의 번호와 그 위의 점.
pub fn nearest(points: &[Vec3], p: Vec3) -> (usize, Vec3) {
    closest(points, p, 1.0)
}

fn closest(points: &[Vec3], p: Vec3, hop: f32) -> (usize, Vec3) {
    let spots = points.windows(2).map(|w| {
        let (leg, to) = (w[1] - w[0], p - w[0]);
        w[0].lerp(w[1], (to.dot(leg) / leg.length_squared().max(1e-6)).clamp(0.0, 1.0))
    });
    spots.enumerate().min_by(|a, b| apart(p, a.1, hop).total_cmp(&apart(p, b.1, hop))).expect("길은 두 점보다 길다")
}

/// 길 위의 점까지 거리의 제곱. 머리 위의 길은 멀게, 길에서 떠오른 높이는 `hop`배로 친다.
fn apart(p: Vec3, at: Vec3, hop: f32) -> f32 {
    let off = p - at;
    (off * Vec3::new(1.0, if off.y < 0.0 { STOREY } else { hop }, 1.0)).length_squared()
}

/// 구역의 화면.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Chase { way: Way, shot: Shot },
    /// 옆에서. 사람을 `at`을 지나는 한 면으로 살살 모은다.
    Side { dir: Vec3, at: Vec3, shot: Shot },
    Fixed(Pose),
    /// 사람이 `run`을 가는 만큼 눈과 바라보는 곳이 저마다의 두 점 사이를 미끄러진다. 잠깐 보여 주는 화면에서는 시간이 옮긴다.
    /// 스틱의 방향은 한가운데의 방향 하나로 늘 같다.
    Rail { run: [Vec3; 2], eye: [Vec3; 2], look: [Vec3; 2], lens: f32 },
}

impl View {
    const fn line(dir: Vec3, shot: Shot) -> Self {
        View::Chase { way: Way::Line(dir), shot }
    }

    pub const fn follow(dir: Vec3) -> Self {
        Self::line(dir, FOLLOW)
    }

    pub const fn behind(dir: Vec3) -> Self {
        Self::line(dir, BEHIND)
    }

    /// 꺾인 길을 따라 뒤에서.
    pub fn along(path: &[Vec3]) -> Self {
        assert!((2..=8).contains(&path.len()), "길은 두 점에서 여덟 점까지다");
        View::Chase { way: Way::Path(std::array::from_fn(|n| path[n.min(path.len() - 1)])), shot: BEHIND }
    }

    /// `axis`를 바깥에서 바라보며 돈다. 스틱을 오른쪽으로 기울이면 둘레를 따라간다.
    pub const fn orbit(axis: Vec3) -> Self {
        View::Chase { way: Way::Round { axis, turn: 0.0 }, shot: ORBIT }
    }

    /// `run` 쪽으로 달리는 사람을 앞에서. 스틱을 아래로 기울이면 달리는 쪽이다.
    pub fn front(run: Vec3) -> Self {
        Self::line(-run, FRONT)
    }

    pub const fn top(dir: Vec3) -> Self {
        Self::line(dir, TOP)
    }

    pub const fn tilted(dir: Vec3) -> Self {
        Self::line(dir, TILTED)
    }

    pub const fn climb(dir: Vec3) -> Self {
        Self::line(dir, CLIMB)
    }

    pub const fn fall(dir: Vec3) -> Self {
        Self::line(dir, FALL)
    }

    /// 뒤 `back`, 위 `up`에서 머리 위 `aim`을 본다. 높은 성의 앞면이 함께 보인다.
    pub const fn far(dir: Vec3, back: f32, up: f32, aim: f32) -> Self {
        Self::line(dir, Shot { back, up, ahead: 0.0, aim, lens: LENS, solid: false })
    }

    pub const fn side(dir: Vec3, at: Vec3) -> Self {
        View::Side { dir, at, shot: SECTION }
    }

    pub const fn fixed(eye: Vec3, target: Vec3) -> Self {
        View::Fixed(Pose::new(eye, target))
    }

    /// 사람이 `run`의 처음에서 끝으로 가는 동안 눈이 `eye`를, 바라보는 곳이 `look`을 따라간다. 눈은 길에서 4~30m 떨어뜨린다.
    pub const fn rail(run: [Vec3; 2], eye: [Vec3; 2], look: [Vec3; 2]) -> Self {
        View::Rail { run, eye, look, lens: LENS }
    }

    /// 시간을 따라 움직이는 화면. 방의 첫인상과 놀이 중에 잠깐 비추는 데 쓴다.
    pub const fn glide(eye: [Vec3; 2], look: [Vec3; 2]) -> Self {
        Self::rail([Vec3::ZERO; 2], eye, look)
    }

    /// `glide`와 같되 처음부터 끝까지 한결같은 빠르기로 간다. 달리는 길이 적힌 화면은 시간으로 비춰도 고르게 간다.
    pub const fn track(eye: [Vec3; 2], look: [Vec3; 2]) -> Self {
        Self::rail([Vec3::ZERO, Vec3::X], eye, look)
    }

    /// 한자리에 선 눈. 사람이 화면의 가장자리로 가면 고개만 돌린다.
    pub const fn watch(eye: Vec3, look: Vec3) -> Self {
        Self::glide([eye; 2], [look; 2])
    }

    /// 눈이 몸을 따라다니지 않는 화면의 한가운데.
    pub fn middle(self) -> Option<Pose> {
        match self {
            View::Fixed(pose) => Some(pose),
            View::Rail { eye, look, lens, .. } => Some(slid(eye, look, lens, 0.5)),
            _ => None,
        }
    }

    /// 흔들림이 적은 설정의 화면. 시야는 늘 같고 눈은 미끄러지지 않는다.
    pub fn still(mut self) -> Self {
        match &mut self {
            View::Rail { eye, look, lens, .. } => (*eye, *look, *lens) = ([eye[0].midpoint(eye[1]); 2], [look[0].midpoint(look[1]); 2], LENS),
            View::Fixed(Pose { lens, .. }) | View::Chase { shot: Shot { lens, .. }, .. } | View::Side { shot: Shot { lens, .. }, .. } => *lens = LENS,
        }
        self
    }

    /// 잠깐 보여 주는 동안 `part`만큼 흐른 때의 화면.
    fn timed(self, part: f32) -> Self {
        let View::Rail { run, eye, look, lens } = self else { return self };
        View::Fixed(slid(eye, look, lens, if run[0] == run[1] { smooth(part) } else { part }))
    }

    /// 양 끝에서도 화면이 스틱의 방향에서 크게 벗어나지 않는지.
    pub(crate) fn steady(self) -> bool {
        let View::Rail { eye, look, .. } = self else { return true };
        (0..2).all(|n| turn(self.dir(Vec3::ZERO), Pose::new(eye[n], look[n]).flat()).abs() < SWAY)
    }

    /// `p`에 선 사람의 화면이 향하는 쪽.
    pub fn dir(self, p: Vec3) -> Vec3 {
        self.turn(p, Vec3::NEG_Z)
    }

    fn turn(self, p: Vec3, now: Vec3) -> Vec3 {
        match self {
            View::Chase { way, .. } => way.dir(p, now),
            View::Side { dir, .. } => dir,
            View::Fixed(_) | View::Rail { .. } => self.middle().map_or(now, Pose::flat),
        }
    }

    pub fn shot(self) -> Option<Shot> {
        match self {
            View::Chase { shot, .. } | View::Side { shot, .. } => Some(shot),
            View::Fixed(_) | View::Rail { .. } => None,
        }
    }

    fn shot_mut(&mut self) -> Option<&mut Shot> {
        match self {
            View::Chase { shot, .. } | View::Side { shot, .. } => Some(shot),
            View::Fixed(_) | View::Rail { .. } => None,
        }
    }

    pub(crate) fn pose(self, focus: Vec3, dir: Vec3) -> Pose {
        match self {
            View::Chase { shot: s, .. } | View::Side { shot: s, .. } => {
                Pose { eye: focus - dir * s.back + Vec3::Y * s.up, target: focus + dir * s.ahead + Vec3::Y * s.aim, lens: s.lens, roll: 0.0 }
            }
            View::Fixed(pose) => pose,
            View::Rail { run: [from, to], eye, look, lens } => {
                let part = ((focus - from).dot(to - from) / (to - from).length_squared().max(1e-6)).clamp(0.0, 1.0);
                slid(eye, look, lens, part)
            }
        }
    }
}

impl View {
    /// 둘러본 쪽 `to`를 이 화면이 허락하는 만큼. 옆에서 보는 방에서는 앞벽 너머로 돌아가지 않는다.
    fn allow(self, p: Vec3, to: Vec3) -> Vec3 {
        let View::Side { dir, .. } = self else { return to };
        let base = self.turn(p, dir);
        Quat::from_rotation_y(turn(base, to).clamp(-PEEK, PEEK)) * base
    }

    /// `spots`가 모두 담기는 화면의 가운데와, 그 가운데에서 눈까지의 거리. `dir`을 향해 이 화면의 각도로 내려다본다.
    pub(crate) fn embrace(self, dir: Vec3, spots: &[Vec3]) -> (Vec3, f32) {
        let shot = self.shot().unwrap_or(FOLLOW);
        let (up, back) = shot.pitch().sin_cos();
        let look = dir * back - Vec3::Y * up;
        let right = look.cross(Vec3::Y).normalize();
        let over = right.cross(look);
        let half = (shot.lens / 2.0).to_radians().tan();
        // 축마다 담을 수 있는 가장 가까운 눈의 깊이와, 그때 눈이 설 자리.
        let fit = |axis: Vec3, half: f32| {
            let low = spots.iter().map(|p| p.dot(axis) + half * p.dot(look)).fold(f32::INFINITY, f32::min) - AROUND;
            let high = spots.iter().map(|p| p.dot(axis) - half * p.dot(look)).fold(f32::NEG_INFINITY, f32::max) + AROUND;
            ((low - high) / (half * 2.0), (low + high) / 2.0)
        };
        // 위에는 체력과 지도가, 아래에는 보스의 체력이 있어 세로는 조금 좁게 쓴다.
        let ((x_deep, x), (y_deep, y)) = (fit(right, half * 1.6), fit(over, half * 0.8));
        let middle = spots.iter().map(|p| p.dot(look)).sum::<f32>() / spots.len() as f32;
        let deep = x_deep.min(y_deep).min(middle - TOGETHER);
        (right * x + over * y + look * middle, middle - deep)
    }

    /// 둘을 함께 담을 때 몸보다 위를 보는 만큼. 여느 눈높이는 둘레의 여유가 대신하므로, 머리 위의 큰 것을 보라고 적은 화면만 올린다.
    fn over(self) -> f32 {
        match self {
            View::Chase { shot, .. } if shot.aim > 4.0 && shot.ahead >= 0.0 => shot.aim,
            _ => 0.0,
        }
    }

    /// 거리만 `far`로 바꾸고 몸보다 `aim`만큼 위를 화면의 가운데에 둔다. 옆에서 보는 화면은 적은 만큼 위를 비춰, 위의 사람이 상태판에 가리지 않는다.
    fn from(mut self, far: f32, aim: f32) -> Self {
        let aside = matches!(self, View::Side { .. });
        if let Some(shot) = self.shot_mut() {
            let (up, back) = shot.pitch().sin_cos();
            // 앞에서 보는 화면도 뒤쫓는 것이 상태판 밑으로 내려오게 적은 만큼 위를 비춘다.
            let aim = if aside || shot.ahead < 0.0 { shot.aim } else { aim };
            *shot = Shot { back: back * far, up: if aside { shot.up } else { up * far }, ahead: 0.0, aim, solid: false, ..*shot };
        }
        self
    }

    /// `apart`만큼 떨어진 두 사람이 온 화면에 함께 담기게 물러설 거리.
    fn wide(self, dir: Vec3, apart: Vec3) -> f32 {
        let Shot { back, up, lens, .. } = self.shot().unwrap_or(FOLLOW);
        let look = (dir * back - Vec3::Y * up).normalize();
        let right = look.cross(Vec3::Y).normalize();
        let half = (lens / 2.0).to_radians().tan();
        // 점프할 자리까지 둘레에 3m를 남긴다.
        let need = |axis: Vec3, half: f32, room: f32| ((apart.dot(axis) / 2.0).abs() + room) / half;
        let far = need(right, half * 1.6, 3.0).max(need(right.cross(look), half, 3.0 + self.over())) + (apart.dot(look) / 2.0).abs();
        far.max(back.hypot(up))
    }
}

/// 구역이 화면을 쓰는 방식.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    /// 어느 쪽을 볼지만 정하고 등 뒤 가까이에서 따라간다.
    Near,
    /// 적은 화면을 그대로 쓴다.
    Keep,
    /// 그대로 쓰되, 둘이 다 이 안에 있으면 한 화면을 함께 본다.
    Both,
}

/// 두 귀퉁이 사이에 선 사람이 보는 화면. 겹치면 앞에 적은 구역이 먼저다.
#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub low: Vec3,
    pub high: Vec3,
    pub view: View,
    pub act: Act,
}

/// 앞의 화면에서 다음 화면으로 가는 길. 몸을 가운데 두고 돌면서 남은 차이를 지운다.
#[derive(Clone, Copy, Debug, Default)]
struct Swing {
    turn: f32,
    eye: Vec3,
    target: Vec3,
    lens: f32,
    left: u32,
    all: u32,
}

impl Swing {
    /// 새 화면에 더할 것. `later`틱 뒤의 것까지 내다본다.
    fn over(&self, to: Pose, anchor: Vec3, later: u32) -> Pose {
        let left = self.left.saturating_sub(later);
        if left == 0 {
            return to;
        }
        let part = smooth(left as f32 / self.all as f32);
        let spin = Quat::from_rotation_y(self.turn * part);
        let place = |at: Vec3, off: Vec3| anchor + spin * (at - anchor + off * part);
        Pose { eye: place(to.eye, self.eye), target: place(to.target, self.target), lens: to.lens + self.lens * part, ..to }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    focus: Vec3,
    /// 화면이 향하는 쪽.
    pub(crate) dir: Vec3,
    /// 스틱을 위로 기울이면 가는 쪽. 보통 `dir`과 같다.
    pub(crate) heading: Vec3,
    /// 마당의 좌판 앞에 서서 물건을 마주 본다. 물러난 뒤에는 밀던 스틱을 놓거나 돌릴 때까지다.
    pub(crate) counter: bool,
    /// 스틱을 기울인 채 구역을 넘어, 놓거나 돌릴 때까지 예전 방향에서 어긋나지 않는다.
    pub(crate) held: bool,
    /// 넘을 때 기울인 쪽. 여기서 멀어지면 바뀐 화면을 보고 돌린 것이다.
    grip: Vec2,
    pub(crate) zone: Option<usize>,
    /// 지금 비추는 화면. 구역이 없으면 `None`이다.
    view: Option<View>,
    pose: Pose,
    lead: Vec3,
    /// 보스 쪽으로 옮긴 만큼.
    lean: Vec3,
    /// 처진 줄의 매듭 쪽으로 옮긴 만큼과 그 속도. 처진 줄이 없으면 보스 쪽이다.
    knot: [Vec3; 2],
    /// 지금 담는 매듭의 자리.
    tied: Option<Vec3>,
    /// 섞는 동안 도는 가운데. 화면이 바뀌어도 끊기지 않는다.
    anchor: Vec3,
    /// 벽에 가려 다가간 비율(1이면 제자리)과 들어 올린 정도.
    near: f32,
    lift: f32,
    /// 가는 속도를 천천히 따른 것.
    going: Vec3,
    /// 옆벽에서 비켜선 만큼.
    aside: Vec3,
    /// 첨탑에서 머리 위와 눈 사이가 트인 비율. 얇은 디딤판이 스칠 때 눈이 튀지 않게 천천히 따라간다.
    gap: f32,
    /// 모형 성에서 올려다볼 거인과, 그를 담으려고 몸을 가운데 두고 옆으로 돌고 위로 든 각(라디안).
    giant: Option<Vec3>,
    gaze: Vec2,
    /// 방의 끝에서 안쪽으로 돌린 만큼(m).
    inward: f32,
    /// 그래도 몸이 가려진 정도. 그리는 쪽에서 둘레의 벽을 그만큼 넓게 비운다.
    veil: f32,
    /// 섞는 길이 벽을 지나지 않게 다가간 비율.
    clear: f32,
    /// 셋을 함께 담는 화면의 가운데가 둘의 몸보다 밑으로 내려간 만큼. 바닥 밑에서 재면 바닥이 눈을 가린 것처럼 보인다.
    sunk: f32,
    swing: Swing,
    /// 둘러본 쪽. 다시 맞추거나 문을 지나기 전에는 구역의 방향 대신 이쪽을 지킨다.
    free: Option<Vec3>,
    /// 둘러보며 눈을 들어 올린 각도(라디안)와, 마지막으로 둘러본 뒤 흐른 틱.
    tip: f32,
    still: u32,
    /// 아직 둘러본 것으로 치지 않은 만큼과, 되돌리기를 눌러 고개를 바로 하는 중인지.
    nudge: f32,
    leveling: bool,
    /// 옆에서 보는 방에서 고개를 돌렸다.
    peek: bool,
    /// 둘이 함께 보는 화면인지와, 둘(과 보스)을 담느라 물러난 거리.
    joint: bool,
    reach: f32,
    center: Vec3,
    /// 섞지 않고 곧바로 옮긴다.
    pub(crate) cut: bool,
}

impl Camera {
    pub(crate) fn new(focus: Vec3, dir: Vec3) -> Self {
        let pose = View::line(dir, STAGE).pose(focus, dir);
        Self { focus, dir, heading: dir, counter: false, held: false, grip: Vec2::ZERO, zone: None, view: None, pose, lead: Vec3::ZERO, lean: Vec3::ZERO, knot: [Vec3::ZERO; 2], tied: None, anchor: focus, near: 1.0, lift: 0.0, going: Vec3::ZERO, aside: Vec3::ZERO, gap: 1.0, giant: None, gaze: Vec2::ZERO, inward: 0.0, veil: 0.0, clear: 1.0, sunk: 0.0, swing: Swing::default(), free: None, tip: 0.0, still: 0, nudge: 0.0, leveling: false, peek: false, joint: false, reach: TOGETHER, center: focus, cut: true }
    }

    pub fn pose(&self) -> Pose {
        self.pose
    }

    pub fn eye(&self) -> Vec3 {
        self.pose.eye
    }

    pub fn target(&self) -> Vec3 {
        self.pose.target
    }

    pub fn veil(&self) -> f32 {
        self.veil
    }

    pub fn right(&self) -> Vec3 {
        self.heading.cross(Vec3::Y)
    }

    /// 스틱이나 마우스로 둘러본 만큼 화면을 돌린다. 싸우는 동안에는 손을 떼면 다시 보스를 향한다.
    fn look(&mut self, p: &Player, view: View, shared: bool, fight: bool) {
        // 방을 막 옮긴 틱에는 아직 앞 방의 방향을 보고 있다.
        if self.cut {
            return;
        }
        let look = p.held.look;
        self.still = if look == Vec2::ZERO { self.still.saturating_add(1) } else { 0 };
        self.leveling = p.held.center || self.leveling && look == Vec2::ZERO;
        if shared || self.leveling || fight && self.still > BACK_TO_FOE {
            (self.free, self.nudge) = (None, 0.0);
            self.tip *= 0.85;
            return;
        }
        // 마우스를 살짝 건드린 것으로는 저절로 따라가는 화면을 놓지 않는다.
        self.nudge = if self.still > 30 { 0.0 } else { self.nudge + look.x };
        if self.free.is_some() || self.nudge.abs() > NUDGE {
            let (now, by) = self.free.map_or((self.dir, self.nudge), |now| (now, look.x));
            self.free = Some(view.allow(p.pos, (Quat::from_rotation_y(-by) * now).with_y(0.0).normalize()));
        }
        let base = view.shot().map_or(0.0, Shot::pitch);
        self.tip = (self.tip - look.y).clamp((PITCH[0] - base).min(0.0), (PITCH[1] - base).max(0.0));
    }

    /// `view`로 사람을 비춘다. `at`은 비출 자리, `lead`는 앞서 비출 만큼, `vel`은 몸의 속도이고, `slow`는 섞는 시간에 곱한다. `turned`면 화면이 막 바뀌었다. `wide`는 화면의 가로세로 비율이다.
    fn follow(&mut self, view: View, (at, lead, vel): (Vec3, Vec3, Vec3), turned: bool, level: &Level, slow: f32, wide: f32) {
        let snap = turned || self.cut;
        let ease = |rate: f32| if snap { 1.0 } else { rate };
        let shown = self.pose;
        let free = self.free.map(|to| view.allow(at, to));
        let want = free.unwrap_or_else(|| view.turn(at, self.dir));
        self.dir = match view {
            _ if snap || free.is_some() => want,
            // 시험 코스의 굽은 길. 마주 보게 되돌아올 때는 아래에서 돌린다.
            View::Chase { way: Way::Line(_), .. } if self.dir.dot(want) > 0.0 => self.dir.lerp(want, 0.06).normalize(),
            View::Chase { way: Way::Foe(_) | Way::Hub(_) | Way::Hall(_), .. } => Quat::from_rotation_y((turn(self.dir, want) * FOE_TURN[0]).clamp(-FOE_TURN[1], FOE_TURN[1])) * self.dir,
            // 너른 마당에서 다른 길로 옮겨 붙을 때 화면이 휙 돌지 않게 천천히 떠나 천천히 멎는다.
            View::Chase { way: Way::Stairs(_), .. } => Quat::from_rotation_y((turn(self.dir, want) * 0.12).clamp(-0.06, 0.06)) * self.dir,
            _ => Quat::from_rotation_y(turn(self.dir, want).clamp(-TURN, TURN)) * self.dir,
        };
        let (dir, head) = (self.dir, at + Vec3::Y * 0.5);
        let shot = view.shot();
        let solid = shot.is_some_and(|s| s.solid);
        let lead = lead.with_y(0.0).clamp_length_max(shot.map_or(LEAD, |s| s.back.max(0.0) * LEAD_PART)).with_y(lead.y);
        // 갱에서 화면이 앞서 가면 갱의 벽이 사람을 가린다.
        let hidden = matches!(view, View::Side { .. }) && level.sight(head, view.pose(at + lead, dir).eye) < 1.0;
        let lead = if hidden { lead * Vec3::Y } else { lead };
        // 벽 쪽으로 돌진해도 화면은 벽 너머로 앞서 가지 않는다.
        let beside = lead.with_y(0.0) - dir * lead.dot(dir);
        let lead = if solid && beside.length() > 0.1 { lead - beside * (1.0 - level.sight(head, head + beside)) } else { lead };
        self.lead += (lead - self.lead) * ease(if hidden { 0.15 } else { 0.06 });
        // 떨어지는 아래를 비추다 바닥 밑까지 내려가면 내려선 사람이 화면 위로 사라진다.
        if self.lead.y < 0.0 {
            let down = Vec3::Y * self.lead.y;
            let hits = level.blocks.iter().filter(|b| b.solid()).filter_map(|b| b.ray(head, down));
            self.lead.y *= hits.fold(1.0, |near: f32, (t, _)| t.min(near));
        }
        let mut goal = at + self.lead;
        match view {
            // 앞으로 달릴 때 눈까지 앞서 가면 몸이 화면 아래로 밀려난다.
            View::Chase { shot, .. } if shot.ahead > 0.0 => goal -= dir * self.lead.dot(dir).max(0.0),
            View::Side { dir, at, .. } => goal -= dir * (goal - at).dot(dir),
            _ => {}
        }
        let slide = Vec3::new(0.25, 0.1, 0.25);
        self.focus += (goal - self.focus) * if snap { Vec3::ONE } else { slide };
        // 둘이 보던 화면이 갈라질 때 옛 가운데에서 끌려오면, 도는 화면이 그만큼 튄다.
        self.anchor += (head - self.anchor) * if snap { Vec3::ONE } else { slide };
        let mut pose = view.pose(self.focus, dir);
        // 조각 맞추는 방의 멎은 화면에서는 눈이 사람을 따라 저 스스로 다가가고 물러난다.
        if let (Some(own), View::Fixed(whole)) = (level.floor.as_ref().and_then(|f| f.glass.puzzle.eye), view) && whole == crate::glass::puzzle::whole() {
            pose = own;
        }
        if let View::Rail { .. } = view {
            pose = pose.hold(self.focus, wide);
        }
        if self.tip != 0.0 {
            let (focus, spin) = (self.focus, Quat::from_axis_angle(dir.cross(Vec3::Y), -self.tip));
            pose = pose.map(|p| focus + spin * (p - focus));
        }
        let gaze = self.giant.filter(|_| self.free.is_none()).map_or(Vec2::ZERO, |at| {
            let side = turn(dir, (at - pose.eye).with_y(0.0).normalize_or(dir));
            let half = ((pose.lens / 2.0).to_radians().tan() * wide * GIANT[0]).atan();
            let rise = |v: Vec3| v.y.atan2(v.with_y(0.0).length());
            let lift = rise(at - pose.eye) - rise(pose.target - pose.eye) - GIANT[2];
            Vec2::new((side - side.clamp(-half, half)).clamp(-GIANT[1], GIANT[1]), lift.clamp(0.0, GIANT[3]))
        });
        self.gaze += (gaze - self.gaze) * ease(0.08);
        if self.gaze != Vec2::ZERO {
            // 눈을 낮추고 나머지는 고개를 든다. 눈이 낮은 담 밑으로 가라앉지도, 사람이 화면 밑으로 밀려나지도 않는다.
            let (focus, spin) = (self.focus, Quat::from_rotation_y(self.gaze.x));
            let lift = |part: f32| Quat::from_axis_angle(dir.cross(Vec3::Y), self.gaze.y * part);
            pose = pose.map(|p| focus + spin * lift(0.7) * (p - focus));
            pose.target = pose.eye + spin * lift(0.3) * spin.inverse() * (pose.target - pose.eye);
        }
        let inward = match (view, &level.floor) {
            (View::Side { shot, .. }, Some(f)) => {
                let ([west, east], x) = (f.span(f.room(at)), self.focus.x);
                let half = shot.back * (shot.lens / 2.0).to_radians().tan() * wide;
                // 방은 동서로 늘어서 있어, 남북을 보는 화면에서만 끝이 옆에 온다.
                ((west + half - x).max(0.0) - (x + half - east).max(0.0)).clamp(-half * INWARD, half * INWARD) * dir.z.abs()
            }
            _ => 0.0,
        };
        self.inward += (inward - self.inward) * ease(0.1);
        pose.target.x += self.inward;
        if solid {
            // 뛰어오른 속도는 곧 사라진다. 제자리에서 오락가락하는 몸에 화면이 흔들리지 않게 천천히 따른다.
            self.going += (vel.with_y(vel.y.min(0.0)) - self.going) * ease(0.08);
            // 내려선 뒤에도 떨어지던 속도를 믿으면 바닥 밑을 내다보고 눈을 당긴다.
            self.going.y = self.going.y.max(vel.y.min(0.0));
            let spots = SOON.map(|t| {
                let way = self.going * t;
                head + way * level.sight(head, head + way)
            });
            // `off`만큼 떨어진 눈까지 트인 비율. 곧 트일 자리면 앞으로 갈 자리들의 평균이고, 아니면 가장 좁은 곳에 맞춘다.
            let open = |off: Vec3| {
                let sights = spots.map(|p| level.sight(p, p + off));
                let mean = sights.iter().sum::<f32>() / sights.len() as f32;
                // 모퉁이를 낀 길에서는 곧 트일 자리라도 벽 속을 지나지 않는다.
                if matches!(view, View::Chase { way: Way::Road(_) | Way::Stairs(_), .. }) {
                    return sights.into_iter().fold(1.0, f32::min);
                }
                if sights[SOON.len() - 1] < 1.0 { sights[0].min(mean) } else { mean }
            };
            // 등 뒤가 벽이면 코앞에 붙는 대신 위로 올라간다.
            let off = pose.eye - head;
            let room = off.length() * open(off);
            let lift = if room < off.length() - 0.01 { ((ROOM - room) / (ROOM - 2.0)).clamp(0.0, 1.0) } else { 0.0 };
            self.lift += (lift - self.lift) * ease(0.05);
            let (flat, rise) = (off.with_y(0.0), off.y.atan2(off.with_y(0.0).length()));
            if self.lift > 0.001 {
                let (up, out) = (rise + (RAISED - rise).max(0.0) * self.lift).sin_cos();
                pose.eye = head + (flat.normalize_or_zero() * out + Vec3::Y * up) * off.length();
            }
            let off = pose.eye - head;
            let near = open(off).max((NEAREST / off.length()).min(1.0));
            self.near = if snap { near } else { self.near + ((near - self.near) * if near < self.near { 0.2 } else { 0.06 }).clamp(-PULL[0] / off.length(), PULL[1] / off.length()) };
            // 바라보는 곳도 함께 당겨야 몸이 화면의 같은 자리에 남는다.
            pose = pose.map(|p| head.lerp(p, self.near));
            let right = dir.cross(Vec3::Y);
            let [left, right_gap] = [-right, right].map(|side| level.gap(pose.eye, side * ASIDE).min(level.gap(head, side * ASIDE)));
            let aside = right * ASIDE * if left < 1.0 && right_gap < 1.0 { (right_gap - left) / 2.0 } else { right_gap - left };
            // 첨탑의 좁은 속에서는 옆벽이 금세 바뀐다. 비켜서는 것이 눈에 튀지 않게 한다.
            let soft = !snap && level.floor.as_ref().is_some_and(|f| f.place == Place::Steeple);
            self.aside += ((aside - self.aside) * ease(0.1)).clamp_length_max(if soft { 0.12 } else { f32::MAX });
            pose.eye += self.aside;
            if let View::Chase { way: Way::Stairs(_), .. } = view {
                // 벽에 등을 대면 가장 가까이 다가간 눈도 벽 속이다. 머리 위에서 벽까지만 물러선다.
                let over = head.with_y(pose.eye.y);
                // 올라간 자리가 천장 위면 그 밑에 머문다.
                let (chest, up) = (head - Vec3::Y * CLEARANCE, over.y - head.y + CLEARANCE + UNDER_LID);
                let over = if up > UNDER_LID { chest + Vec3::Y * (level.gap(chest, Vec3::Y * up) * up - UNDER_LID).max(0.0) } else { over };
                pose.eye.y = over.y;
                let (open, off) = (level.sight(over, pose.eye), pose.eye - over);
                let next = self.gap + (open - self.gap).clamp(-0.10, 0.05);
                let walled = || level.blocks.iter().any(|b| b.solid() && b.push_out(over + off * next, 0.15).is_some());
                self.gap = if soft && !(open < next && walled()) { next } else { open };
                pose.eye = over + off * self.gap;
            }
        } else {
            if let (View::Chase { way: Way::Hall(_), .. }, Some(f)) = (view, &level.floor) {
                let hall = &f.stage.plots[0];
                if let Shape::Box(half) = hall.shape {
                    pose.eye.z = pose.eye.z.clamp(hall.top.z - half.y + OFF_WALL, hall.top.z + half.y - OFF_WALL);
                }
            }
            (self.near, self.lift, self.going, self.aside) = (1.0, 0.0, vel, Vec3::ZERO);
        }
        let summit = level.floor.as_ref().is_some_and(|f| f.place == Place::Summit);
        if summit {
            // 둘이 함께 보는 화면은 앞을 겨누지 않는다.
            pose = crate::summit::stair::indoors(pose, shot.is_some_and(|s| s.ahead == 0.0));
        }
        if turned {
            let anchor = self.anchor;
            let mut spin = turn(dir, shown.flat());
            // 마주 보게 돌 때는 트인 쪽으로 돈다.
            if spin.abs() > 2.6 {
                let room = |spin: f32| level.sight(anchor, anchor + Quat::from_rotation_y(spin / 2.0) * (pose.eye - anchor));
                let other = spin - spin.signum() * std::f32::consts::TAU;
                spin = if room(other) > room(spin) + 0.1 { other } else { spin };
            }
            let back = Quat::from_rotation_y(-spin);
            let from = shown.map(|p| back * (p - anchor) + anchor);
            let (eye, target) = (from.eye - pose.eye, from.target - pose.target);
            let ticks = (BLEND[0] + spin.abs() * BLEND[1] + eye.length() * BLEND[2]).min(BLEND_MOST) * slow;
            self.swing = Swing { turn: spin, eye, target, lens: shown.lens - pose.lens, left: ticks as u32, all: ticks as u32 };
            self.clear = 1.0;
        }
        self.swing.left = if self.cut { 0 } else { self.swing.left.saturating_sub(1) };
        let head = head + Vec3::Y * self.sunk;
        // 지나갈 길을 조금 앞서 살펴 벽에 닿기 전에 다가간다. 벽 너머에 서는 화면이면 끝에서는 그냥 지난다.
        let mut free = 1.0;
        if self.swing.left > 0 {
            let part = self.swing.left as f32 / self.swing.all as f32;
            let sight = [0, 6, 12, 18].map(|later| level.sight(head, self.swing.over(pose, self.anchor, later).eye)).into_iter().fold(1.0, f32::min);
            free = 1.0 - (1.0 - sight) * if solid { 1.0 } else { (part * 2.0).min(1.0) };
        }
        self.pose = self.swing.over(pose, self.anchor, 0);
        let far = self.pose.eye.distance(head);
        let free = free.max((NEAREST / far).min(1.0));
        self.clear = if self.cut { 1.0 } else { self.clear + ((free - self.clear) * if free < self.clear { 0.2 } else { 0.06 }).clamp(-PULL[0] / far, PULL[0] / far) };
        if self.clear < 0.999 {
            self.pose = self.pose.map(|p| head.lerp(p, self.clear));
        }
        if summit {
            self.pose = crate::summit::stair::indoors(self.pose, false);
        }
        let hidden = matches!(view, View::Chase { .. } | View::Rail { .. }) && level.gap(head, self.pose.eye - head) < 1.0;
        self.veil += (f32::from(hidden) - self.veil) * ease(0.12);
    }
}

/// `from`에서 `to`로 도는 각도(라디안). 둘 다 수평이다.
fn turn(from: Vec3, to: Vec3) -> f32 {
    from.cross(to).y.atan2(from.dot(to))
}

/// 눈과 바라보는 곳이 저마다의 두 점 사이를 `part`만큼 간 화면. 두 점이 같으면 조금도 떨리지 않는다.
fn slid(eye: [Vec3; 2], look: [Vec3; 2], lens: f32, part: f32) -> Pose {
    let at = |[from, to]: [Vec3; 2]| from + (to - from) * part;
    Pose { eye: at(eye), target: at(look), lens, roll: 0.0 }
}

pub fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

impl Floor {
    /// 옆에서 보는 구역이면 깊이의 방향과 그 면의 한 점.
    pub(crate) fn plane(&self, p: Vec3) -> Option<(Vec3, Vec3)> {
        match self.zones[self.zone(p, None)?].view {
            View::Side { dir, at, .. } => Some((dir, at)),
            _ => None,
        }
    }

    /// `p`가 있는 구역. 경계에서 화면이 오락가락하지 않게 지금 구역은 1m 넓게 본다.
    fn zone(&self, p: Vec3, now: Option<usize>) -> Option<usize> {
        let inside = |(n, z): (usize, &Zone)| {
            let margin = if now == Some(n) { 1.0 } else { 0.0 };
            p.cmpge(z.low - margin).all() && p.cmple(z.high + margin).all()
        };
        self.zones.iter().enumerate().position(inside)
    }
}

impl World {
    /// 구역의 화면. 제 화면을 지키겠다고 적은 구역이 아니면 모두 등 뒤 가까이에서 따라간다. 그때 구역은 어느 쪽을 볼지만 정한다.
    pub(crate) fn view(&self, zone: usize) -> Option<View> {
        let &Zone { view, act, .. } = self.level.floor.as_ref()?.zones.get(zone)?;
        if act != Act::Near {
            return Some(if self.calm { view.still() } else { view });
        }
        // 방을 함께 보는 화면은 `shared`가 따로 정한다. 상점은 움직이지 않는 한 화면이라 흔들릴 일이 없다.
        let calm = self.calm && self.place() != Place::Shop;
        let mut view = if view.middle().is_some() && self.place() != Place::Shop { View::follow(view.dir(Vec3::ZERO)) } else { view };
        match &mut view {
            View::Chase { shot, .. } => *shot = shot.close(),
            // 단면은 앞뒤가 보여야 하므로 조금만 다가간다.
            View::Side { shot, .. } => (shot.back, shot.up) = (shot.back * SIDE, shot.up * SIDE),
            View::Fixed(_) | View::Rail { .. } => {}
        }
        // 시야가 넓어지고 좁아지는 것도 멀미를 부른다.
        if let Some(shot) = view.shot_mut().filter(|_| calm) {
            shot.lens = LENS;
        }
        Some(view)
    }

    /// 둘로 나눈 화면을 위아래로 놓는 방인지.
    pub fn stacked(&self) -> bool {
        let who = self.players.iter().flatten().next();
        self.level.floor.as_ref().zip(who).is_some_and(|(f, p)| f.stacked.contains(&f.room(p.pos)))
    }

    /// 놀던 화면 대신 방의 첫인상이나 멀리서 벌어지는 일을 잠깐 비추는 중인지.
    pub fn revealing(&self) -> bool {
        self.reveal.is_some()
    }

    /// 처음 들어선 방이면 그 방을 보여 주는 화면을 켠다.
    pub(crate) fn reveal(&mut self, room: usize) {
        // 이긴 장면을 보는 동안 짝이 들어와도 끊지 않는다.
        if self.level.floor.as_ref().is_some_and(|f| f.well.scene > 0) {
            return;
        }
        let new = self.level.floor.as_ref().filter(|f| !f.visited[room]);
        self.reveal = new.and_then(|f| f.reveals.iter().find(|r| r.0 == room)).map(|r| (r.1, 0, if self.place().remade() { DESCENT } else { REVEAL }));
    }

    /// 놀이를 멈추지 않고 `ticks`동안 `view`를 비춘다. 싸우거나 회오리 밖에서 떠 있거나 적이 가까워 눈을 떼면 안 될 때와, 누군가 그 화면에 담기지 않을 때와, 흔들림이 적은 설정에서는 비추지 않고 `false`다.
    pub(crate) fn moment(&mut self, view: View, ticks: u32) -> bool {
        let held = |p: &Player| self.level.floor.as_ref().is_some_and(|f| f.spells.whirls(p.pos));
        let safe = |p: &Player| (p.ground.is_some() || held(p) || p.ride.is_some() || p.stream.is_some() || p.adrift > 0) && !self.level.enemies.iter().any(|e| e.alive && e.pos.distance(p.pos) < DANGER);
        let free = !self.calm && self.reveal.is_none() && self.level.floor.as_ref().is_some_and(|f| f.fighting().is_none());
        let free = free && self.players.iter().flatten().filter(|p| p.active()).all(|p| safe(p) && view.timed(0.0).middle().is_some_and(|pose| pose.frames(p.pos)));
        if free {
            self.reveal = Some((view, 0, [ticks; 2]));
        }
        free
    }

    pub(crate) fn step_cameras(&mut self) {
        // 활주와 놀이는 한 화면을 제 눈으로 비춘다. 끝나면 거기서부터 보통 화면으로 미끄러져 간다.
        if let Some(pose) = self.staged_view() {
            for c in &mut self.cameras {
                let dir = pose.flat();
                // 흔들림이 적은 설정에서는 기울이지도 시야를 넓히지도 않는다.
                let pose = if self.calm { Pose { lens: c.pose.lens, roll: 0.0, ..pose } } else { pose };
                (c.pose, c.dir, c.heading, c.view, c.zone, c.free, c.held, c.cut, c.joint) = (pose, dir, dir, None, None, None, false, false, false);
            }
            (self.one_screen, self.reveal) = (true, None);
            return;
        }
        let rival = self.level.floor.as_ref().and_then(Floor::fighting).map(|b| b.pos);
        // 버블에 싸인 사람은 돌아갈 자리에 있는 것으로 본다.
        let spot = |p: &Player| if p.active() { p.pos } else { p.safe };
        let floor = self.level.floor.as_ref();
        let nest = rival.is_some() && floor.is_some_and(|f| embraced(f.place));
        let crossing = floor.is_some_and(|f| matches!(f.place, Place::Keep | Place::Steeple) && self.players.iter().flatten().any(|p| p.active() && f.stage.guide(p.pos).is_some()));
        // 첨탑에서 오르는 동안은 위에서 기다리는 볕뉘보다 길과 사람을 가까이 담는다.
        let near = rival.filter(|_| !crossing || self.place() == Place::Keep);
        // 사람에게 가장 가까운 처진 줄. 막 끊긴 줄도 두 끝이 튕기는 1초 동안은 비춘다.
        let sagging = |people: &[Vec3], tied: Option<Vec3>| {
            let knots = floor.filter(|_| nest)?.props.iter().filter(|p| p.kind == PropKind::Plate && (p.hp > 0.0 || p.ticks < 60)).map(|p| p.pos);
            let far = |at: &Vec3| people.iter().map(|p| p.distance(*at)).fold(f32::INFINITY, f32::min) - if tied == Some(*at) { TIED } else { 0.0 };
            knots.min_by(|a, b| far(a).total_cmp(&far(b)))
        };
        let zones: [Option<usize>; 2] =
            std::array::from_fn(|i| floor?.zone(spot(self.players[i].as_ref()?), self.cameras[i].zone));
        // 둘이 떨어진 거리는 보지 않는다. 화면의 수는 방과, 함께 보겠다고 적은 구역만 정한다.
        let shared = match (floor, &self.players) {
            (Some(f), [Some(a), Some(_)]) => f.shared.iter().find(|s| s.0 == f.room(spot(a))).map(|s| s.1).or_else(|| crate::summit::shared(self)),
            _ => None,
        };
        let pair = self.players.each_ref().map(|p| p.as_ref().map(spot));
        // 보스와 싸우는 동안에는 둘이 한 화면을 본다. 소개하는 장면이 이미 한 화면이라 이어진다.
        // 너새의 무대에서는 혼자여도 너새와 처진 줄을 함께 담는다. 둘러보기는 그대로다.
        // 그 무대에 막 올라섰을 때와 이긴 뒤에도 한 화면이라, 싸움 앞뒤로 갈라졌다 합쳐지지 않는다.
        let rivals = floor.and_then(|f| f.fighting().or(f.boss.as_ref().filter(|_| f.place == Place::Roof)));
        let duo = match (floor.zip(rivals), pair) {
            (Some((f, boss)), [Some(a), Some(b)]) if shared.is_none() => [a, b].iter().all(|p| f.room(*p) == f.room(boss.home)).then_some([a, b]),
            (Some(_), [Some(a), None] | [None, Some(a)]) if nest => Some([a, a]),
            _ => None,
        };
        // 둘이 함께 들어서면 합치고, 한 사람이라도 넉넉히 벗어나면 나눈다.
        let now = self.cameras[0].zone.filter(|_| self.cameras.iter().all(|c| c.joint && !c.cut && c.zone == self.cameras[0].zone));
        let both = match (floor, pair) {
            (Some(f), [Some(a), Some(b)]) if shared.is_none() && duo.is_none() => {
                let within = |z: &Zone| [a, b].iter().all(|p| p.cmpge(z.low - APART).all() && p.cmple(z.high + APART).all());
                let joint = |n: &usize| f.zones.get(*n).is_some_and(|z| z.act == Act::Both);
                // 둘 다 다음 함께 보는 구역에 들어섰으면, 앞 구역의 둘레에 남아 있어도 바로 그리로 옮긴다.
                zones[0].filter(joint).filter(|_| zones[0] == zones[1]).or(now.filter(joint).filter(|&n| within(&f.zones[n])))
            }
            _ => None,
        };
        let zones = both.map_or(zones, |n| [Some(n); 2]);
        // 움직이지 않는 화면을 함께 보는 방에서는 합치고 나눌 때 옮길 것이 없다.
        let joint = matches!(shared, Some(View::Chase { .. })) || both.is_some() || duo.is_some();
        if duo.is_some() && !self.solo() && !self.cameras[0].joint {
            self.cameras[1] = self.cameras[0];
            self.prev_cameras[1] = self.prev_cameras[0];
        }
        // 멈춰 서서 둘러보지 않으면 곧 제 화면으로 돌아간다.
        let moving = self.players.iter().flatten().any(|p| p.held.stick.length() > TILT);
        let opening = self.reveal.is_some_and(|r| r.2 == DESCENT && r.1 + 1 < DESCENT[1]);
        // 우물 마당의 이긴 장면은 화면이 멈춰 있다.
        let held = self.level.floor.as_ref().is_some_and(|f| f.well.scene > 0);
        self.reveal = self.reveal.map(|(view, ticks, most)| (view, ticks + 1, most)).filter(|&(_, ticks, most)| (!self.calm || held) && ticks < most[usize::from(!moving)]);
        // 종루에서 내려오다 말고 걷기 시작하면, 지붕을 뚫고 미끄러지지 않고 바로 등 뒤로 바뀐다.
        if opening && self.reveal.is_none() {
            self.cameras.iter_mut().for_each(|c| c.cut = true);
        }
        // 놀이 중에 비추는 화면은 걷는 사람이 벗어나면 바로 그친다.
        let framed = |pose: Pose| self.players.iter().flatten().filter(|p| p.active()).all(|p| pose.frames(p.pos));
        self.reveal = self.reveal.filter(|&(view, ticks, [least, most])| least != most || view.timed(ticks as f32 / most as f32).middle().is_some_and(framed));
        // 움직이는 화면은 온 화면에 한 번만 보여 준다. 끝나면 둘로 갈라지며 저마다의 사람에게 내려온다.
        self.one_screen = shared.is_some() || joint && !self.solo() || !self.solo() && matches!(self.reveal, Some((View::Rail { .. }, ..)));
        let slow = if self.calm { CALM } else { 1.0 };
        // `render.rs`에서 그리는 화면의 비율. 좁거나 납작하면 시야를 맞춰 넓히고 좁힌다.
        let wide = if self.solo() || self.one_screen { 16.0 / 9.0 } else if self.stacked() { 2.2 } else { 1.1 };
        // 너새를 이기고 떨어지는 상. 돌지 않는 화면은 그때 한 번, 가운데의 권양대가 가리지 않는 쪽으로 바꾼다.
        let spoil = floor.filter(|f| f.place == Place::Roof).and_then(|f| f.sign.as_ref());
        if self.calm && spoil.is_some_and(|s| s.ticks == 1) {
            self.cameras.iter_mut().for_each(|c| c.cut = true);
        }
        for i in 0..2 {
            let Some(p) = &self.players[i] else { continue };
            // 옮겨 다니는 무대에서는 자리마다 화면이 다르다. 건너가는 동안에는 가야 할 자리를 보는 보통 화면이다.
            let here = duo.map_or(p.pos, |[a, b]| a.midpoint(b));
            // 그렝이가 걸어서 건너오는 동안은 그 자리의 화면 대신 오는 그를 본다.
            let coming = floor.is_some_and(|f| f.place == Place::Keep && f.stage.held);
            let field = || floor.filter(|f| !self.calm && !coming && f.boss.as_ref().is_some_and(|b| f.room(b.home) == f.room(p.pos))).and_then(|f| f.stage.field(f.stage.phase).filter(|f| f.holds(here))?.view);
            let counter = crate::well::counter(self, i);
            let own = shared.or_else(|| crate::summit::shot(self, i)).or(counter).or_else(|| zones[i].filter(|_| duo.is_none()).and_then(|n| self.view(n)).map(|view| crate::steeple::board::lead(self, i, crate::belfry::porch::lead(self, i, view)))).or_else(field);
            // 제 화면이 없는 자리에서도 놀이 중에 비추는 화면은 보인다.
            let view = own.map(|own| self.reveal.map_or(own, |r| r.0)).or(self.reveal.filter(|r| r.2[0] == r.2[1]).map(|r| r.0));
            let mut camera = self.cameras[i];
            // 첨탑에서 떨어져 방울에 싸인 사람은 돌아갈 널이 몇 미터 떨어져 있다. 화면은 거기로 미끄러져 간다.
            let caught = self.place() == Place::Steeple && !p.active() && camera.anchor.distance(spot(p) + Vec3::Y * 0.5) > 1.5;
            let turned = !camera.cut && (view != camera.view || joint != camera.joint || caught);
            // 한 화면이 막 합쳐졌다. 그 뒤로는 무대가 옮겨 가도 미끄러져 간다.
            // 여는 화면이나 비추던 순간이나 멈춘 화면이 끝나도 새로 합친 것과 같다. 그동안 둘의 가운데를 따라가지 않았다.
            let fresh = camera.cut || !camera.joint || camera.view.is_some_and(|v| v.middle().is_some());
            let kept = |zone: Option<usize>| floor.zip(zone).and_then(|(f, n)| f.zones.get(n)).is_some_and(|z| z.act != Act::Near);
            let kept = [zones[i], camera.zone].map(kept);
            let merged = kept.contains(&true) && joint != camera.joint;
            camera.joint = joint;
            // 옛 층은 들어설 때도 천천히 따라붙는다.
            camera.cut &= view.is_some() || self.level.tall();
            let was = camera.dir;
            // 좁은 반쪽 화면에서도 보스가 보이게 그쪽을 조금 더 비춘다.
            let lean = near.map_or(Vec3::ZERO, |b| ((b - p.pos) * Vec3::new(0.45, 0.0, 0.3)).clamp_length_max(6.0));
            // 돌지 않는 화면은 그만큼 더 옮기고 물러나야 둘이 다 담긴다. 보스가 순간 이동을 해도 천천히 옮긴다.
            // 보스가 순간이동해도 화면은 미끄러져 간다.
            let (goal, rate) = if self.calm { (lean * Vec3::new(1.15, 1.0, 1.0), 0.1) } else { (lean, 0.3) };
            let was_lean = camera.lean;
            camera.lean = if camera.cut { lean } else { camera.lean + (goal - camera.lean) * rate };
            let lean = camera.lean;
            let moving = if p.active() { p.ride.unwrap_or(p.vel) } else { Vec3::ZERO };
            let mut body = (spot(p) + lean, lead(p), moving);
            let ahead = self.level.view(self.level.progress(here));
            let stage = match floor {
                Some(f) if self.calm && f.stage.center.is_some() && embraced(f.place) => View::line(spoil.map_or(ahead, |s| s.view), NEST),
                // 둥근 무대는 돌지 않으면 등 뒤의 보스가 안 보이므로 높이 올라간다.
                Some(f) if self.calm && f.stage.center.is_some() => View::tilted(ahead),
                // 흔들림이 적은 설정에서는 돌지 않는다.
                Some(f) if self.calm => {
                    let shot = duel(f.place);
                    View::line(ahead, Shot { back: shot.back * 1.25, up: shot.up * 1.25, lens: LENS, ..shot })
                }
                Some(f) => {
                    let beside = f.boss.as_ref().filter(|_| f.place == Place::Belfry).and_then(|b| crate::belfry::dial::beside(b, &f.stage, camera.dir));
                    let way = match f.stage.center.filter(|_| f.boss.as_ref().is_some_and(|b| f.room(b.home) == f.room(p.pos))) {
                        // 싸우기 전과 뒤에는 들어온 쪽에서 홀의 끝을 본다.
                        Some(hub) if f.stage.hall => Way::Hall(rival.unwrap_or(hub.with_x(hub.x + 100.0))),
                        // 당목이 종 기둥으로 달려가 박혀 있는 동안에는 그 줄의 옆으로 돌아, 터진 종과 매달린 몸이 나란히 보인다.
                        Some(_) if nest && beside.is_some() => Way::Hub(here + beside.unwrap_or_default() * 100.0),
                        // 너새는 사람의 바깥쪽에 서서 당긴다. 화면의 가운데에서 재면 그 등 뒤에서 보게 되므로 사람에게서 잰 쪽을 멀리 적는다.
                        Some(hub) if nest => Way::Hub(rival.map_or(hub, |foe| here + (hub.lerp(foe, NEST_LEAN) - here) * 100.0)),
                        // 건너가는 사람은 다음 자리를, 먼저 닿은 사람은 다리로 오는 그를 마주 본다.
                        Some(hub) if coming && f.stage.guide(here).is_none() => Way::Hub(rival.map_or(hub, |foe| here + (foe - here) * 100.0)),
                        // 옛 성과 첨탑에서 다음 자리로 건너는 동안은 길을 따라 본다. 앞만 눌러도 다리목에 닿는다.
                        Some(hub) => match Some(&f.stage).filter(|_| crossing).and_then(|s| crate::keep::foot::road(s, here)) {
                            // 등지고 있었으면 홱 돌지 않고 조금씩 돌아선다.
                            Some(road) => Way::Line(Quat::from_rotation_y(turn(camera.dir, road).clamp(-1.0, 1.0)) * camera.dir),
                            None => Way::Hub(rival.map_or(hub, |foe| hub.lerp(foe, HUB_LEAN))),
                        },
                        None => rival.map_or(Way::Line(ahead), Way::Foe),
                    };
                    View::Chase { way, shot: duel(f.place) }
                }
                None => View::line(ahead, STAGE),
            };
            // 흔들림이 적은 설정에서는 제 화면을 지키는 구역을 드나들 때 섞지 않고 자른다. 잡고 있던 스틱의 방향은 그대로다.
            // 새 1층에서 레일을 내려설 때는 활주의 화면에서 이어지므로 섞는다.
            let sharp = self.calm && turned && kept.contains(&true) && !(camera.view.is_none() && self.place() == Place::Roof);
            let slow = if sharp { 0.0 } else { slow };
            let mut shown = view.unwrap_or(stage);
            if let Some((_, ticks, [_, most])) = self.reveal {
                shown = shown.timed(ticks as f32 / most as f32);
            }
            // 함께 보는 화면은 누구의 것도 아니므로 돌리지 않는다.
            camera.look(p, shown, self.one_screen || self.reveal.is_some() || shown.middle().is_some(), rival.is_some() || kept[0]);
            // 옆에서 보는 방에서 고개를 돌리면 벽 사이로 들어와 등 뒤에서 본다.
            let askew = match (shown, camera.free) {
                (View::Side { dir, .. }, Some(free)) => Some((dir, turn(dir, free).abs())),
                _ => None,
            };
            let peek = askew.is_some_and(|(_, by)| by > ASKEW[0]);
            if peek {
                let shot = BEHIND.close();
                shown = View::line(camera.dir, Shot { lens: if self.calm { LENS } else { shot.lens }, ..shot });
            }
            let turned = turned || !camera.cut && peek != camera.peek;
            camera.peek = peek;
            // 함께 보는 화면은 둘의 가운데에서 둘이(싸울 때는 보스까지) 다 담길 만큼 물러선다.
            let around = |camera: &Camera, at: Vec3| if turned || camera.cut { shown.turn(at, camera.dir) } else { camera.dir };
            let fit = if let Some([a, b]) = duo {
                let middle = a.midpoint(b);
                // 보스가 순간이동해도 화면은 미끄러져 간다. 너새를 이긴 뒤에는 떨어지는 상까지 셋을 담는다.
                let spoil = spoil.map(|s| s.pos.with_y(s.foot + crate::sign::TALL));
                let goal = near.or(spoil).map_or(Vec3::ZERO, |foe| (foe - middle).clamp_length_max(REACH));
                camera.lean = if fresh { goal } else { was_lean + (goal - was_lean) * 0.07 };
                let foe = middle + camera.lean;
                // 너새의 무대에서는 사람에게 가장 가까운 처진 매듭까지 담는다. 매듭이 생기거나 바뀌거나 되감겨도 용수철처럼 천천히 떠나 천천히 멎는다.
                camera.tied = sagging(&[a, b], camera.tied);
                let goal = camera.tied.map_or(goal, |at| (at - middle).clamp_length_max(REACH));
                let [at, speed] = &mut camera.knot;
                *speed += ((goal - *at) * SETTLE - *speed * 2.0) * SETTLE * DT;
                *at += *speed * DT;
                if fresh {
                    camera.knot = [goal, Vec3::ZERO];
                }
                // 너새는 키가 커서 가운데만 담으면 머리나 발이 판에 가린다.
                // 그렝이는 머리 위에 덮개돌까지 매달므로, 위쪽 판 밑으로 내려오게 그만큼 위를 담는다. 볕뉘는 머리 위로 줄을 잡고 매달린다.
                let keep = floor.is_some_and(|f| matches!(f.place, Place::Keep | Place::Steeple));
                let spots = [a, b, foe, middle + camera.knot[0], foe + Vec3::Y * if keep { 3.0 } else { 1.6 }, foe - Vec3::Y * 1.6];
                Some(shown.embrace(around(&camera, middle), &spots[..if nest || keep { 6 } else { 3 }]))
            } else if let ([Some(a), Some(b)], true, View::Chase { .. } | View::Side { .. }) = (pair, joint, shown) {
                let middle = a.midpoint(b);
                Some((middle, shown.wide(around(&camera, middle), b - a)))
            } else {
                None
            };
            if let Some((center, far)) = fit {
                camera.reach = if fresh { far } else { camera.reach + ((far - camera.reach) * if far > camera.reach { 0.25 } else { 0.03 }).min(GLIDE) };
                // 한 사람이 돌아올 자리로 옮겨져도 화면은 미끄러져 간다.
                camera.center = if fresh { center } else { camera.center + (center - camera.center).clamp_length_max(GLIDE) };
                body = (camera.center, Vec3::ZERO, Vec3::ZERO);
                shown = shown.from(camera.reach, if joint && duo.is_none() { shown.over() } else { 0.0 });
            } else if view.is_none() {
                body = (p.pos + lean, Vec3::ZERO, Vec3::ZERO);
            } else if let View::Rail { .. } = shown {
                // 달리는 쪽을 앞서 비추면 눈이 몸보다 먼저 가 버린다.
                body.1 = Vec3::ZERO;
            }
            camera.sunk = duo.map_or(0.0, |[a, b]| (a.y.min(b.y) - body.0.y).max(0.0));
            // 비추던 몸이 둘의 가운데로 옮겨 가는 동안 도는 가운데까지 따라가면 화면이 튄다.
            if merged {
                camera.anchor = body.0 + Vec3::Y * 0.5;
            }
            let tilt = camera.pose.roll;
            camera.giant = crate::keep::model::gaze(self, i);
            camera.follow(shown, body, turned, &self.level, slow, wide);
            // 한 화면을 함께 보면 둘의 기울기를 반씩 섞는다. 기울어도 스틱의 방향은 그대로다.
            let bank = floor.filter(|_| !self.calm && self.reveal.is_none()).map_or(0.0, |f| if self.one_screen { (f.bank[0] + f.bank[1]) / 2.0 } else { f.bank[i] });
            camera.pose.roll = if self.calm { 0.0 } else if camera.cut { bank.clamp(-BANK, BANK) } else { tilt + (bank.clamp(-BANK, BANK) - tilt) * BANKING };
            // 처음 보여 주는 화면이 떠 있어도 스틱은 제 화면을 따른다.
            let dir = own.filter(|_| self.reveal.is_some()).map_or(camera.dir, |own| own.turn(spot(p), was));
            let moved = zones[i] != camera.zone || camera.counter && counter.is_none();
            if moved && !camera.held {
                camera.grip = p.held.stick;
            }
            camera.held = !camera.cut && p.held.stick.length() > TILT && (camera.held || moved) && p.held.stick.angle_to(camera.grip).abs() < GRIP;
            // 바뀐 뒤에도 잡고 있으면 예전 방향을 지키되, 도는 화면에서는 함께 돈다.
            // 길을 따라 스스로 도는 화면은 구역마다 방향이 같아 지킬 것이 없다. 종탑에서는 미끄러지는 화면도 길이 가는 쪽을 본다.
            // 좌판에서 물러나는 사람은 등 뒤로 화면이 돌아와도 밀던 쪽으로 간다.
            camera.held &= camera.free.is_none() && (camera.counter || !matches!(self.place(), Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit) && !matches!(own, Some(View::Chase { way: Way::Road(_) | Way::Stairs(_), .. })));
            camera.counter = counter.is_some() || camera.counter && camera.held;
            camera.heading = if !camera.held { dir } else if turned { camera.heading } else { Quat::from_rotation_y(turn(was, camera.dir)) * camera.heading };
            // 종탑의 멎은 화면에서는 저마다 화면이 바라보는 곳의 벽 쪽이 앞이다. 앞만 눌러도 길의 끝에 닿는다.
            if let (Place::Belfry, Some(View::Fixed(pose))) = (self.place(), own) {
                camera.heading = (pose.target + pose.flat() * 11.0 - p.pos).with_y(0.0).normalize_or(dir);
            }
            // 옛 성의 고리에서는 화면이 갱 건너를 비스듬히 보아도 스틱은 길을 따른다.
            if let (Place::Keep, Some(View::Chase { .. }), None) = (self.place(), own, camera.free) && let Some(ahead) = crate::keep::ring::ahead(spot(p), p.held.stick.y) {
                camera.heading = ahead;
            }
            // 첨탑의 길은 굽이가 많다. 화면이 둘의 가운데를 보아도 스틱은 저마다의 길을 따른다.
            if let (Place::Steeple, Some(View::Chase { .. }), None) = (self.place(), own, camera.free) && let Some(ahead) = crate::steeple::heading(self, i) {
                camera.heading = ahead;
            }
            // 꼭대기에서는 마루의 멎은 화면에서도 앞이 저마다 갈 데다.
            if let (Place::Summit, Some(_), None) = (self.place(), own, camera.free) && let Some(ahead) = crate::summit::heading(self, i, dir) {
                camera.heading = ahead;
            }
            // 조금 돌린 동안에는 여전히 좌우로 걷는다.
            if let Some((side, _)) = askew.filter(|(_, by)| *by < ASKEW[1]) {
                camera.heading = side;
            }
            (camera.zone, camera.view) = (zones[i], view);
            if std::mem::take(&mut camera.cut) || sharp {
                self.prev_cameras[i] = camera;
            }
            self.cameras[i] = camera;
        }
    }

    /// 둘 다 새 자리로 옮긴 뒤 화면을 섞지 않고 바로 비춘다.
    pub(crate) fn cut_cameras(&mut self) {
        self.cameras.iter_mut().for_each(|c| (c.cut, c.free, c.tip) = (true, None, 0.0));
        if let Some(room) = self.room() {
            self.reveal(room);
        }
        self.step_cameras();
    }
}

/// 달리는 쪽과 떨어지는 아래로 화면을 앞서 옮길 만큼.
fn lead(p: &Player) -> Vec3 {
    // 공을 타면 몸이 아니라 공이 움직인다.
    let flat = p.ride.unwrap_or(p.vel).with_y(0.0) * LEAD_TIME;
    let drop = (p.vel.y + DROP_SPEED).min(0.0) * 0.6;
    if p.active() { flat.clamp_length_max(LEAD).with_y(drop) } else { Vec3::ZERO }
}

impl Level {
    // 배치는 5m는 물러설 수 있게 한다. 그보다 좁은 곳에서도 벽 속에 들어가지는 않는다.
    /// `head`에서 `eye`까지 벽에 가리지 않고 물러설 수 있는 비율.
    fn sight(&self, head: Vec3, eye: Vec3) -> f32 {
        let (far, hit) = (eye.distance(head), self.gap(head, eye - head));
        if hit < 1.0 { (hit - CLEARANCE / far).max(0.0) } else { 1.0 }
    }

    /// `way`로 가다 벽에 닿는 곳(`way`의 몇 배인지). 닿지 않으면 1이다.
    fn gap(&self, from: Vec3, way: Vec3) -> f32 {
        self.screens().filter_map(|b| b.ray(from, way)).fold(1.0, |near, (t, _)| t.min(near))
    }

    /// 카메라를 가리는 것.
    fn screens(&self) -> impl Iterator<Item = &Block> {
        // 마을에서는 얇은 널과 지붕도, 숲 앞의 보이지 않는 울도 카메라를 막는다.
        let roof = self.floor.as_ref().is_some_and(|f| f.place.remade());
        self.blocks.iter().filter(move |b| b.solid() && (roof && (b.look == Look::Stage || b.look == Look::Unseen && b.half.y > 25.0) || (b.half.y * 2.0 > THIN || b.half.x.min(b.half.z) > NARROW) && !matches!(b.look, Look::Unseen | Look::Low(_) | Look::Barrier | Look::Ball(_) | Look::Pillar(_))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::PLACES;
    use crate::garden::{hill::TOWER, nest::columns};
    use crate::rpg::Skill;
    use crate::{Input, RADIUS};

    const IDLE: Input = Input::IDLE;
    const SOUTH: f32 = 20.0;

    /// 넓은 방 하나를 구역으로 채운 세계.
    fn world(players: usize, zones: &[(f32, f32, View)]) -> World {
        let mut l = Level::rooms(Place::Rooms, &[[-40.0, 80.0]], 78.0);
        l.chamber([-40.0, 80.0], [-SOUTH, SOUTH], [10.0, 10.0, 10.0, 0.8]);
        for &(west, east, view) in zones {
            l.zone(Vec3::new(west, -20.0, -SOUTH), Vec3::new(east, 60.0, SOUTH), view);
        }
        let mut w = World::new(l);
        w.party.skills = vec![Skill::DoubleJump];
        (0..players).for_each(|i| w.join(i));
        w
    }

    fn put(w: &mut World, i: usize, x: f32, y: f32, z: f32) {
        let p = w.players[i].as_mut().unwrap();
        p.pos = Vec3::new(x, y + RADIUS, z);
        (p.vel, p.ground, p.safe) = (Vec3::ZERO, None, p.pos);
    }

    fn at(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos
    }

    fn run(w: &mut World, ticks: u32, inputs: [Input; 2]) {
        (0..ticks).for_each(|_| w.step(inputs));
    }

    fn pose(w: &World, i: usize) -> [Vec3; 2] {
        [w.cameras[i].eye(), w.cameras[i].target()]
    }

    /// `at`이 가로 1280, 세로 720의 전체 화면에 담기는지.
    fn seen(Pose { eye, target, lens, .. }: Pose, at: Vec3) -> bool {
        let ahead = (target - eye).normalize();
        let right = ahead.cross(Vec3::Y).normalize();
        let to = at - eye;
        let half = (lens / 2.0).to_radians().tan();
        let (deep, x, y) = (to.dot(ahead), to.dot(right), to.dot(right.cross(ahead)));
        deep > 1.0 && (x / deep).abs() < half * 1280.0 / 720.0 && (y / deep).abs() < half
    }

    /// 구역이 생기기 전의 식을 그대로 옮겨 견준다.
    #[test]
    fn old_floors_keep_their_camera() {
        let levels = PLACES.map(Level::of).into_iter().filter(|l| !l.tall()).chain([Level::greybox()]);
        for level in levels {
            let mut w = World::new(level);
            (0..2).for_each(|i| w.join(i));
            let mut old = w.cameras.map(|c| (c.focus, c.dir));
            let place = w.place();
            for _ in 0..1500 {
                w.step([w.bot(0), w.bot(1)]);
                if w.place() != place || w.paused() {
                    break;
                }
                let rival = w.level.floor.as_ref().and_then(Floor::fighting).map(|b| b.pos);
                for (i, (focus, dir)) in old.iter_mut().enumerate() {
                    let p = at(&w, i);
                    let lean = rival.map_or(Vec3::ZERO, |b| ((b - p) * Vec3::new(0.5, 0.0, 0.3)).clamp_length_max(5.0));
                    *focus += (p + lean - *focus) * Vec3::new(0.25, 0.1, 0.25);
                    *dir = dir.lerp(w.level.view(w.level.progress(p)), 0.06).normalize();
                    assert_eq!(pose(&w, i), [*focus - *dir * 10.0 + Vec3::Y * 6.0, *focus + *dir * 5.0 + Vec3::Y * 0.5], "{place:?} {}", w.tick);
                    assert_eq!(w.cameras[i].heading, *dir);
                }
                assert!(!w.one_screen);
            }
        }
    }

    #[test]
    fn views_blend_without_a_jump_and_do_not_flicker() {
        let mut w = world(1, &[(-40.0, 20.0, View::follow(Vec3::NEG_Z)), (20.0, 80.0, View::top(Vec3::NEG_Z))]);
        put(&mut w, 0, 19.0, 0.0, 0.0);
        run(&mut w, 60, [IDLE; 2]);
        let (mut turns, mut zone) = (0, w.cameras[0].zone);
        for t in 0..240 {
            // 넘어갔다가 경계로 돌아와 오락가락한다.
            let x = if t < 60 { 19.0 + t as f32 * 0.05 } else { 20.5 + if t / 6 % 2 == 0 { 0.4 } else { -0.4 } };
            put(&mut w, 0, x, 0.0, 0.0);
            let before = pose(&w, 0)[0];
            w.step([IDLE; 2]);
            assert!(pose(&w, 0)[0].distance(before) < 1.5, "{t}");
            turns += u32::from(w.cameras[0].zone != zone);
            zone = w.cameras[0].zone;
        }
        assert_eq!((turns, w.cameras[0].swing.left), (1, 0));
        // 위에서 보던 방도 등 뒤에서 가파르게 내려다본다.
        let off = pose(&w, 0)[0] - at(&w, 0);
        assert!((off.y.atan2(off.z) - STEEP).abs() < 0.05 && off.length() < CLOSE[2] + 0.5, "{off}");
    }

    /// 화면이 돈 것을 보고 스틱을 놓지 않은 채 굴려도 새 화면을 따른다.
    #[test]
    fn rolling_the_stick_takes_the_new_view() {
        let mut w = world(1, &[(-40.0, 0.0, View::follow(Vec3::NEG_Z)), (0.0, 80.0, View::behind(Vec3::X))]);
        put(&mut w, 0, -8.0, 0.0, 0.0);
        run(&mut w, 2, [IDLE; 2]);
        run(&mut w, 95, [Input { stick: Vec2::X, ..IDLE }, IDLE]);
        assert!(w.cameras[0].held && w.cameras[0].heading == Vec3::NEG_Z);
        for t in 0..150 {
            let stick = Vec2::from_angle((t as f32 / 45.0).min(1.0) * std::f32::consts::FRAC_PI_2);
            w.step([Input { stick, ..IDLE }, IDLE]);
        }
        assert!(at(&w, 0).x > 30.0 && at(&w, 0).z.abs() < 8.0, "{}", at(&w, 0));
    }

    /// 설 수 있는 자리에서 두 번 뛰어도 화면이 돌지 않는다. 경계는 뛰어 닿는 높이보다 위에 있다.
    #[test]
    fn no_jump_turns_the_view() {
        for place in PLACES.into_iter().chain([Place::Roof, Place::Well, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple, Place::Summit]) {
            let mut level = Level::of(place);
            let floor = level.floor_mut().clone();
            let solid: Vec<&Block> = level.blocks.iter().filter(|b| b.solid()).collect();
            for b in solid.iter().filter(|b| !matches!(b.look, Look::Unseen | Look::Barrier | Look::Ball(_)) && b.half.x > 0.6 && b.half.z > 0.6) {
                let steps = |half: f32| (0..=((half * 2.0 - 0.8) / 1.5) as usize).map(move |n| 0.4 - half + n as f32 * 1.5);
                for (x, z) in steps(b.half.x).flat_map(|x| steps(b.half.z).map(move |z| (x, z))) {
                    let off = Vec3::new(x, b.half.y + 0.51, z);
                    // 우물 마당과, 문이 비스듬한 셋째 방과 둥근 넷째 방은 큰 상자까지 돌아가 있어, 돌리지 않으면 허공을 잰다.
                    let p = b.center + if matches!(place, Place::Well | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple) || place == Place::Roof && floor.room(b.center) >= 2 { b.rot * off } else { off };
                    let Some(here) = floor.zone(p, None).filter(|_| solid.iter().all(|c| c.push_out(p, 0.45).is_none())) else { continue };
                    if place == Place::Roof && nearest(crate::roof::track(p), p).1.distance(p) > 6.0 {
                        continue;
                    }
                    if place == Place::Belfry && crate::belfry::off(&floor, p) > 2.0 || place == Place::Glass && crate::glass::off(&floor, p) > 2.0 || place == Place::Keep && crate::keep::off(&floor, p) > 2.0 || place == Place::Steeple && crate::steeple::off(p) > 2.0 {
                        continue;
                    }
                    // 꼭대기에서 내려오는 계단에서는 뛰지 못한다.
                    if place == Place::Summit && floor.room(p) == crate::summit::DOWN {
                        continue;
                    }
                    // 마당에서 계단으로 뛰어오르면 계단을 따라 돈다. 우물 마당은 길 위에서 뛸 때만 본다.
                    if let View::Chase { way: Way::Stairs(lines), .. } = floor.zones[here].view
                        && on(lines, p).is_none()
                    {
                        continue;
                    }
                    // 너새의 지붕은 셋째 방에서야 두 번 뛰기를 배우므로, 그 앞은 한 번 뛰는 높이까지, 길에서 6m 안만 본다.
                    let reach = if place == Place::Roof && floor.room(p) < 2 { 3.2 } else { 6.0 };
                    let free = solid.iter().filter_map(|b| b.ray(p, Vec3::Y * 6.5)).fold(6.5f32, |low, (t, _)| low.min(t * 6.5 - 0.5)).min(reach);
                    let top = p + Vec3::Y * free;
                    let Some(there) = floor.zone(top, Some(here)) else { continue };
                    // 우물 마당은 보던 쪽으로 길의 차례를 고르므로 뛰기 전에 보던 쪽에서 잰다.
                    let before = floor.zones[here].view.dir(p);
                    let after = floor.zones[there].view;
                    let turned = before.angle_between(if matches!(place, Place::Well | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple) { after.turn(top, before) } else { after.dir(top) }).to_degrees();
                    assert!(turned < 40.0, "{place:?} {} {p} {here}->{there} {turned:.0}도", floor.room(p));
                }
            }
        }
    }

    #[test]
    fn stick_keeps_its_direction_until_let_go() {
        let up = Input { stick: Vec2::Y, ..IDLE };
        let mut w = world(1, &[(-40.0, 20.0, View::follow(Vec3::X)), (20.0, 80.0, View::follow(Vec3::NEG_Z))]);
        put(&mut w, 0, 10.0, 0.0, 0.0);
        run(&mut w, 2, [IDLE; 2]);
        // 동쪽을 보는 화면에서 위로 달리다 북쪽을 보는 화면으로 넘어간다.
        run(&mut w, 200, [up, IDLE]);
        assert!(w.cameras[0].zone == Some(1) && at(&w, 0).x > 30.0 && at(&w, 0).z.abs() < 0.01, "{}", at(&w, 0));
        run(&mut w, 1, [IDLE; 2]);
        run(&mut w, 60, [up, IDLE]);
        assert!(at(&w, 0).z < -3.0, "{}", at(&w, 0));
    }

    /// 화면의 수는 방과, 둘이 함께 보겠다고 적은 구역이 정한다. 그 밖에는 붙어 있든 끝에서 끝까지 벌어지든 바뀌지 않는다.
    #[test]
    fn distance_never_changes_the_number_of_screens() {
        for place in PLACES.into_iter().chain([Place::Roof, Place::Well, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple, Place::Summit]) {
            // 나란히 내려오는 마지막 계단만은 곁에 있으면 한 화면이다(`summit::tests::side_by_side`).
            for room in (0..Level::of(place).floor_mut().edges.len() - 1).filter(|&n| place != Place::Summit || n != crate::summit::DOWN) {
                let mut w = World::new(Level::of(place));
                (0..2).for_each(|i| w.join(i));
                // 방의 첫인상은 `a_gliding_opening_fills_one_screen`에서 본다. 여기서는 끝난 뒤를 잰다.
                w.reveal = None;
                let [west, east] = w.level.floor_mut().span(room);
                let floor = w.level.floor_mut();
                // 너새의 무대는 방 전체가 한 화면이다.
                let one = floor.shared.iter().any(|s| s.0 == room) || place == Place::Roof && room == crate::garden::nest::ROOM;
                let joint: Vec<Zone> = floor.zones.iter().filter(|z| z.act == Act::Both).copied().collect();
                for apart in [0.0, 0.1, 0.5, 1.0, 0.0] {
                    put(&mut w, 0, west + 1.0, 1.0, 0.0);
                    put(&mut w, 1, west + 1.0 + (east - west - 2.0) * apart, 1.0 + 30.0 * apart, 0.0);
                    w.step_cameras();
                    // 함께 보는 구역의 둘레에서는 앞서 합친 화면이 조금 더 이어진다.
                    let inside = |z: &Zone, room: f32| (0..2).all(|i| at(&w, i).cmpge(z.low - room).all() && at(&w, i).cmple(z.high + room).all());
                    if joint.iter().all(|z| inside(z, 0.0) == inside(z, APART)) {
                        assert_eq!(w.one_screen, one || joint.iter().any(|z| inside(z, 0.0)), "{place:?} {room} {apart}");
                    }
                    let one = w.one_screen;
                    assert!(!one || pose(&w, 0) == pose(&w, 1) || w.cameras.iter().any(|c| c.swing.left > 0));
                }
                w.leave(1);
                w.step_cameras();
                assert!(!w.one_screen, "혼자면 나눌 것도 합칠 것도 없다");
            }
        }
    }

    /// 옆에서 보는 방의 끝에 서면 안쪽을 더 비추되, 눈은 제자리에 있어 사람이 화면에 남는다. 가운데에서는 똑바로 본다.
    #[test]
    fn side_views_turn_inward_at_the_ends_of_a_room() {
        for (x, sign) in [(-39.0, 1.0), (20.0, 0.0), (79.0, -1.0)] {
            let mut w = world(1, &[(-40.0, 80.0, View::side(Vec3::NEG_Z, Vec3::ZERO))]);
            put(&mut w, 0, x, 0.0, 0.0);
            run(&mut w, 120, [IDLE; 2]);
            let [eye, target] = pose(&w, 0);
            assert!((eye.x - at(&w, 0).x).abs() < 0.1 && (target.x - eye.x) * sign >= 0.0, "{x} {eye} {target}");
            assert_eq!((target.x - eye.x).abs() > 3.0, sign != 0.0, "{x} {eye} {target}");
            assert!(seen(w.cameras[0].pose(), at(&w, 0)));
        }
    }

    /// 한 화면인 방은 설 수 있는 곳이 모두 그 화면에 들어온다.
    #[test]
    fn shared_rooms_fit_on_one_screen() {
        for place in PLACES.into_iter().chain([Place::Roof, Place::Well, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple, Place::Summit]) {
            let mut level = Level::of(place);
            let floor = level.floor_mut().clone();
            for &(room, view) in &floor.shared {
                let [west, east] = floor.span(room);
                let tops = level.blocks.iter().filter(|b| b.solid() && !matches!(b.look, Look::Unseen | Look::Hedge) && (west..east).contains(&b.center.x));
                // 갱을 두른 벽의 꼭대기에는 설 수 없다.
                let tops = tops.filter(|b| b.half.x > 1.5 && b.center.y + b.half.y < 45.0);
                let spots = tops.flat_map(|b| [-1.0, 1.0].map(|side| b.center + Vec3::new(side * (b.half.x - 0.5), b.half.y + 1.0, 0.0)));
                for at in spots.chain(floor.camps.iter().copied().filter(|c| floor.room(*c) == room)) {
                    assert!(seen(view.pose(Vec3::ZERO, view.dir(Vec3::ZERO)), at.with_x(at.x.clamp(west + 0.5, east - 0.5))), "{place:?} {room} {at}");
                }
            }
        }
    }

    #[test]
    fn camera_stays_out_of_walls() {
        let mut w = world(1, &[(-40.0, 80.0, View::follow(Vec3::X))]);
        // 뒤가 넓게 트인 곳에서는 제자리에, 벽 앞에서는 벽 앞에 선다.
        put(&mut w, 0, 0.0, 0.0, 0.0);
        run(&mut w, 60, [IDLE; 2]);
        assert!((at(&w, 0).x - pose(&w, 0)[0].x - FOLLOW.close().back).abs() < 0.05);
        put(&mut w, 0, -33.0, 0.0, 0.0);
        w.cameras[0].cut = true;
        for t in 0..400 {
            let stick = Vec2::from_angle(t as f32 * 0.05) * 0.8;
            w.step([Input { stick, ..IDLE }, IDLE]);
            let eye = pose(&w, 0)[0];
            let deep = w.level.blocks.iter().filter(|b| b.look != Look::Unseen).filter_map(|b| b.push_out(eye, 0.1)).map(|d| d.1).fold(0.0, f32::max);
            assert!(deep < 0.6 && eye.distance(at(&w, 0)) > NEAREST - 0.5, "{t} {eye} {deep}");
        }
    }

    /// 봇이 온 방을 지나는 동안 화면이 튀거나 홱 돌거나 뒤통수에 붙지 않는다.
    #[test]
    fn no_room_jolts_the_camera() {
        for place in PLACES.into_iter().chain([Place::Roof, Place::Well, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple, Place::Summit]) {
            for (people, calm) in [(2, false), (1, false), (1, true)] {
                let mut w = World::new(Level::of(place));
                w.calm = calm;
                if matches!(place, Place::Heart | Place::Throne) {
                    [crate::rpg::GUST, crate::rpg::FLAME, crate::rpg::TIDE].into_iter().for_each(|n| w.party.own(n));
                }
                (0..people).for_each(|i| w.join(i));
                while w.time() < 60 * 900 && (w.place() == place || place == Place::Garden && w.place() == Place::Rooms) && w.finished.is_none() {
                    let was = w.players.each_ref().map(|p| p.as_ref().filter(|p| p.active()).map(|p| p.pos));
                    w.step([w.bot(0), w.bot(1)]);
                    for i in (0..people).filter(|_| !w.paused()) {
                        let p = w.players[i].as_ref().unwrap();
                        // 돌아올 자리로 옮겨진 틱은 뺀다.
                        if !p.active() || was[i].is_none_or(|at| at.distance(p.pos) > 1.0) {
                            continue;
                        }
                        let (new, old) = (w.cameras[i].pose, w.prev_cameras[i].pose);
                        let (gone, turned, gap) = (new.eye.distance(old.eye), (new.target - new.eye).angle_between(old.target - old.eye), new.eye.distance(p.pos));
                        let what = format!("{place:?} {:?} {people}명 {calm} {}틱 {:.0} 눈 {gone:.1} 돎 {:.1} 틈 {gap:.1}", w.room(), w.tick, p.pos, turned.to_degrees());
                        assert!(gone < 2.0 && turned < 0.1 && gap > NEAREST - 0.8, "{what}");
                        // 흔들림이 적은 설정에서는 여는 화면도 비추는 순간도 기울기도 시야의 변화도 없다.
                        assert!(!calm || w.reveal.is_none() && new.roll == 0.0 && new.lens == old.lens, "{what}");
                    }
                }
            }
        }
    }

    /// 서쪽에서 동쪽으로 30m를 가는 동안 남쪽 위에서 나란히 미끄러지는 눈.
    fn track() -> View {
        let run = [Vec3::new(-10.0, 0.0, 0.0), Vec3::new(20.0, 0.0, 0.0)];
        View::rail(run, run.map(|p| p + Vec3::new(0.0, 5.0, 15.0)), run)
    }

    /// 갈래마다 하나씩.
    fn kinds() -> Vec<View> {
        let axis = Vec3::new(20.0, 0.0, -10.0);
        let mut all: Vec<View> = [Vec3::NEG_Z, Vec3::X].into_iter().flat_map(|d| [View::follow(d), View::behind(d), View::front(d), View::top(d), View::tilted(d), View::climb(d), View::fall(d), View::side(d, Vec3::ZERO)]).collect();
        all.extend([View::orbit(axis), View::along(&[Vec3::new(-30.0, 0.0, 0.0), Vec3::new(30.0, 0.0, 0.0), Vec3::new(30.0, 0.0, 15.0)])]);
        all.extend([View::far(Vec3::NEG_Z, 27.0, 8.0, 5.0), View::fixed(Vec3::new(25.0, 20.0, 15.0), Vec3::ZERO), track()]);
        all
    }

    /// 어느 화면에서 어느 화면으로 가든 눈도 방향도 시야도 튀지 않고, 몸을 뚫거나 머리 위로 뒤집히지 않는다. 도중에 되돌아가도 같다.
    #[test]
    fn every_change_of_view_is_smooth() {
        for (from, to) in kinds().into_iter().flat_map(|a| kinds().into_iter().map(move |b| (a, b))) {
            for (calm, act) in [false, true].into_iter().flat_map(|calm| [(calm, Act::Near), (calm, Act::Keep)]) {
                let mut w = world(1, &[(-40.0, 0.0, from), (0.0, 80.0, to)]);
                w.level.floor_mut().zones.iter_mut().for_each(|z| z.act = act);
                // 벽에 가까이 붙는 일은 따로 본다.
                w.level.blocks.truncate(1);
                w.calm = calm;
                put(&mut w, 0, -8.0, 0.0, 0.0);
                run(&mut w, 60, [IDLE; 2]);
                let mut x = -8.0;
                for t in 0..260 {
                    x += if (60..84).contains(&t) { -0.2 } else { 0.15 };
                    put(&mut w, 0, x, 0.0, 0.0);
                    w.step([IDLE; 2]);
                    // 자른 틱에는 앞의 화면도 새 화면이라 두 틱 사이에 번지지 않는다.
                    let (old, new) = (w.prev_cameras[0], w.cameras[0]);
                    let what = format!("{act:?} {from:?} -> {to:?} {t}틱 {x}");
                    let (a, b) = (new.target() - new.eye(), old.target() - old.eye());
                    assert!(new.eye().distance(old.eye()) < 1.7, "{what} 눈 {}", new.eye().distance(old.eye()));
                    assert!(a.angle_between(b) < 0.125, "{what} 방향 {}", a.angle_between(b));
                    assert!((new.pose.lens - old.pose.lens).abs() < 1.0, "{what} 시야");
                    assert!(new.eye().distance(at(&w, 0)) > NEAREST, "{what} 몸에 닿는다");
                    assert!(a.y.abs() < a.length() * 0.999, "{what} 뒤집힌다");
                    assert!((new.heading.length() - 1.0).abs() < 1e-3 && new.heading.y.abs() < 1e-3, "{what}");
                }
            }
        }
    }

    /// 벽에 바짝 붙어 있다가 먼 화면으로 가도 끊지 않는다. 끊는 것은 문이 화면을 덮은 때뿐이다.
    #[test]
    fn leaving_a_wall_still_blends() {
        let mut w = world(1, &[(-40.0, 0.0, View::follow(Vec3::NEG_Z)), (0.0, 80.0, View::side(Vec3::NEG_Z, Vec3::ZERO))]);
        w.level.wall(Vec3::new(-10.0, 0.0, 3.0), Vec3::new(10.0, 12.0, 4.0), Look::Prop);
        put(&mut w, 0, -1.5, 0.0, 0.0);
        run(&mut w, 60, [IDLE; 2]);
        for t in 0..200 {
            put(&mut w, 0, 2.0, 0.0, 0.0);
            let before = pose(&w, 0)[0];
            w.step([IDLE; 2]);
            assert!(pose(&w, 0)[0].distance(before) < 1.7, "{t}");
        }
        assert!((pose(&w, 0)[0].z - SECTION.back * SIDE).abs() < 0.1);
    }

    /// 모퉁이가 있는 좁은 길에서 화면이 바뀌어도 눈이 벽을 스칠 뿐 속에 들지 않는다.
    #[test]
    fn blends_go_around_walls() {
        let path = [Vec3::new(-35.0, 0.0, 12.0), Vec3::new(20.0, 0.0, 12.0), Vec3::new(20.0, 0.0, -15.0)];
        for last in [View::behind(Vec3::X), View::follow(Vec3::NEG_Z), View::climb(Vec3::NEG_X), View::front(Vec3::NEG_Z)] {
            let mut w = world(1, &[(-40.0, 14.0, View::along(&path)), (14.0, 80.0, last)]);
            w.level.wall(Vec3::new(-40.0, 0.0, 2.0), Vec3::new(14.0, 20.0, 5.0), Look::Prop);
            w.level.wall(Vec3::new(26.0, 0.0, -20.0), Vec3::new(29.0, 20.0, 20.0), Look::Prop);
            let mut hidden = 0;
            for t in 0..420 {
                let goal = if t < 260 { path[0].lerp(path[1], t as f32 / 260.0) } else { path[1].lerp(path[2], (t - 260) as f32 / 160.0) };
                put(&mut w, 0, goal.x, 0.0, goal.z);
                w.step([IDLE; 2]);
                let eye = pose(&w, 0)[0];
                let deep = w.level.blocks.iter().filter(|b| b.look != Look::Unseen).filter_map(|b| b.push_out(eye, 0.05)).map(|d| d.1).fold(0.0, f32::max);
                assert!(deep < 0.6, "{last:?} {t} {eye} {deep}");
                hidden = if w.level.sight(at(&w, 0) + Vec3::Y * 0.5, eye) > 0.9 { 0 } else { hidden + 1 };
                assert!(hidden < 10, "{last:?} {t} {eye} 가렸다");
            }
        }
    }

    /// 오른쪽만 누르고 있으면 둘레를 한 바퀴 돈다. 화면은 늘 몸을 사이에 두고 축을 본다.
    #[test]
    fn orbit_carries_the_stick_all_the_way_round() {
        let axis = Vec3::new(20.0, 0.0, 0.0);
        let mut w = world(1, &[(-40.0, 80.0, View::orbit(axis))]);
        put(&mut w, 0, 20.0, 0.0, 9.0);
        run(&mut w, 30, [IDLE; 2]);
        let (mut gone, mut old) = (0.0, w.cameras[0]);
        for t in 0..600 {
            w.step([Input { stick: Vec2::X, ..IDLE }, IDLE]);
            let (now, off) = (w.cameras[0], at(&w, 0) - axis);
            let step = turn(old.heading, now.heading);
            assert!((0.0..0.05).contains(&step.abs()) && step >= 0.0, "{t} {step}");
            assert!(now.eye().distance(old.eye()) < 0.8, "{t}");
            assert!((7.0..12.5).contains(&off.with_y(0.0).length()), "{t} {off}");
            assert!(now.dir.dot(-off.with_y(0.0).normalize()) > 0.99, "{t}");
            (gone, old) = (gone + step, now);
            if gone > std::f32::consts::TAU {
                return;
            }
        }
        panic!("한 바퀴를 못 돌았다: {gone}");
    }

    /// 앞만 누르고 있으면 꺾인 길을 따라간다. 옆으로 누른 채 들어와도 어긋난 만큼 그대로 따라 돈다.
    #[test]
    fn holding_forward_follows_the_bends() {
        let path = [Vec3::new(-30.0, 0.0, 10.0), Vec3::new(20.0, 0.0, 10.0), Vec3::new(20.0, 0.0, -14.0)];
        let mut w = world(1, &[(-40.0, -20.0, View::follow(Vec3::NEG_Z)), (-20.0, 80.0, View::along(&path))]);
        put(&mut w, 0, -28.0, 0.0, 10.0);
        run(&mut w, 30, [IDLE; 2]);
        let mut end = false;
        for t in 0..600 {
            // 북쪽을 보는 화면에서 오른쪽으로 달려 들어온다.
            w.step([Input { stick: Vec2::X, ..IDLE }, IDLE]);
            let p = at(&w, 0);
            assert!((-34.0..26.0).contains(&p.x) && p.z < 16.0, "{t} {p}");
            end |= p.z < -5.0;
        }
        assert!(end, "{}", at(&w, 0));
        run(&mut w, 1, [IDLE; 2]);
        assert_eq!(w.cameras[0].heading, w.cameras[0].dir);
    }

    #[test]
    fn a_new_room_is_shown_once_and_never_when_calm() {
        for (calm, stick) in [(false, 0.0), (false, 1.0), (true, 0.0)] {
            let mut w = world(0, &[(-40.0, 80.0, View::behind(Vec3::X))]);
            w.level.floor_mut().reveals.push((0, View::far(Vec3::NEG_Z, 30.0, 12.0, 4.0)));
            w.calm = calm;
            w.join(0);
            let mut shown = 0;
            for _ in 0..200 {
                w.step([Input { stick: Vec2::Y * stick, ..IDLE }, IDLE]);
                shown += u32::from(w.cameras[0].view != w.view(0));
                // 보여 주는 동안에도 위는 앞이다.
                assert!(w.cameras[0].heading.dot(Vec3::X) > 0.999);
            }
            assert_eq!(shown, if calm { 0 } else { REVEAL[usize::from(stick == 0.0)] - 1 });
            assert_eq!(w.cameras[0].swing.left, 0);
            w.cut_cameras();
            assert!(w.reveal.is_none());
        }
    }

    /// 함께 보는 방은 둘이 끝에서 끝까지 벌어져도 따라가는 한 화면에 담긴다.
    #[test]
    fn one_screen_holds_two_wherever_they_stand() {
        for view in [View::tilted(Vec3::NEG_Z), View::follow(Vec3::X), View::top(Vec3::NEG_Z)] {
            let mut w = world(2, &[(-40.0, 80.0, view)]);
            w.level.floor_mut().shared.push((0, view));
            for (a, b) in [([-38.0, 0.0], [70.0, 0.0]), ([0.0, 18.0], [0.0, -18.0]), ([0.0, 0.0], [1.0, 1.0]), ([-30.0, -15.0], [20.0, 15.0])] {
                put(&mut w, 0, a[0], 0.0, a[1]);
                put(&mut w, 1, b[0], 0.0, b[1]);
                run(&mut w, 120, [IDLE; 2]);
                assert_eq!(pose(&w, 0), pose(&w, 1));
                assert!((0..2).all(|i| seen(w.cameras[0].pose(), at(&w, i))), "{view:?} {a:?} {b:?}");
            }
        }
    }

    /// 무도회장의 옆벽에 붙어 싸워도 눈은 홀 안쪽에 떨어져 있어 벽이 화면의 한쪽을 덮지 않는다.
    #[test]
    fn the_hall_camera_keeps_off_the_side_walls() {
        use crate::crystal::ballroom::{CENTER, HALF};
        for (side, x) in [-1.0f32, 1.0].into_iter().flat_map(|side| [-31.0, 31.0].map(|x| (side, x))) {
            let mut w = crate::boss::tests::arena(Place::Crystal, 9, &[0]);
            for _ in 0..240 {
                let boss = w.level.floor_mut().boss.as_mut().unwrap();
                (boss.pos, boss.dazed) = (CENTER + Vec3::new(0.0, 1.7, -side * 6.0), 100);
                w.players[0].as_mut().unwrap().seat(CENTER + Vec3::new(x, RADIUS, side * (HALF[1] - 0.8)), Vec3::X);
                w.step([IDLE; 2]);
            }
            let c = &w.cameras[0];
            assert!(c.eye().z.abs() <= HALF[1] - OFF_WALL + 0.01 && seen(c.pose(), at(&w, 0)), "{side} {x} {}", c.eye());
        }
    }

    /// 보스와 싸우는 동안 사람과 보스가 모두 담기고, 보스가 순간 이동을 해도 화면은 천천히 돈다.
    #[test]
    fn duels_keep_the_boss_in_the_picture() {
        for place in PLACES.into_iter().filter(|p| *p != Place::Hub).chain([Place::Keep, Place::Steeple]) {
            for (people, calm) in [(1, false), (1, true), (2, false), (2, true)] {
                let mut w = World::new(Level::of(place));
                w.calm = calm;
                (0..people).for_each(|i| w.join(i));
                let floor = w.level.floor_mut();
                let start = floor.stage.field(0).map_or(floor.boss.as_ref().unwrap().home.with_y(0.0) * Vec3::X - Vec3::X * 12.0, |f| f.start());
                (0..people).for_each(|i| put(&mut w, i, start.x, 0.0, start.z + i as f32 * 2.0 - 1.0));
                // 방에 처음 들어설 때 비추는 화면은 싸움에 앞선 일이다.
                w.level.floor_mut().visited.fill(true);
                w.cut_cameras();
                let (mut all, mut lost, mut far) = (0, [0; 2], 0f32);
                let on_road = |w: &World| w.players.iter().flatten().any(|p| w.level.floor.as_ref().is_some_and(|f| f.stage.guide(p.pos).is_some()));
                for _ in 0..3600 {
                    let (old, old_road) = (w.cameras, on_road(&w));
                    w.step([w.bot(0), w.bot(1)]);
                    let Some(boss) = w.level.floor.as_ref().and_then(Floor::fighting).map(|b| b.pos).filter(|_| !w.paused()) else { continue };
                    // 옛 성과 첨탑에서 다음 자리로 건너는 동안은 싸움이 아니라 길을 따라 본다.
                    let road = matches!(place, Place::Keep | Place::Steeple) && old_road | on_road(&w);
                    let most = if road { TURN } else { FOE_TURN[1] };
                    for (now, old) in w.cameras.iter().zip(old).filter(|_| all > 0) {
                        let step = turn(old.dir, now.dir).abs();
                        // 자리를 옮기며 화면이 바뀌는 동안은 `no_room_jolts_the_camera`가 본다.
                        assert!(now.swing.left > 0 || step <= most + 1e-4 && (!calm || step < 1e-4), "{place:?} {} {step}", w.tick);
                    }
                    // 보스가 먼저 다음 섬으로 달아나고 사람이 뒤따라 건너는 동안은 싸움이 아니다.
                    let crossing = |p: &Player| w.level.floor.as_ref().is_some_and(|f| f.stage.guide(p.pos).is_some());
                    // 둘이 싸우는 동안에는 언제나 한 화면이고 두 화면의 카메라는 같다.
                    assert_eq!(w.one_screen, people == 2, "{place:?} {}", w.tick);
                    assert!(people == 1 || pose(&w, 0) == pose(&w, 1), "{place:?} {}", w.tick);
                    for i in (0..people).filter(|&i| w.players[i].as_ref().is_some_and(|p| p.active() && !crossing(p))) {
                        all += 1;
                        let pose = w.cameras[i].pose();
                        far = far.max(pose.eye.distance(at(&w, i)));
                        for (n, at) in [at(&w, i), boss].into_iter().enumerate() {
                            lost[n] += u32::from(!seen(pose, at));
                        }
                    }
                }
                println!("{place:?} {people}명 calm={calm} 사람 {} 보스 {} / {all} 가장 먼 눈 {far:.0}m", lost[0], lost[1]);
                assert!(all > 1500 * people as u32, "{place:?} {all}");
                assert!(calm || lost[0] * 100 < all && lost[1] * 40 < all, "{place:?} {people}명 {lost:?}/{all}");
            }
        }
    }

    /// `phase`단계에 머물며 자동 입력으로 싸우는 동안 상태판과 지도와 보스의 체력에 가린 몫. 너새의 머리와 발, 사람의 머리와 발, 줄이 처진 동안 화면이 담는 매듭(가장 가까운 것보다 `TIED`보다 멀지는 않다), 처진 동안 이 셋 가운데 하나라도, 늘 하나라도의 차례다. 사람의 가운데 키(픽셀)와 눈이 한 틱에 가장 멀리 간 거리도 돌려준다.
    fn hidden_in_the_nest(calm: bool, who: &[usize], phase: u32) -> ([f32; 5], f32, [f32; 2]) {
        // 1280×720에서 잰 왼쪽 위와 오른쪽 아래. 1920×1080에서도 비율이 같다. `hud.rs`의 `status`와 `map`과 `rival`에서 옮겼다. 혼자면 제 판만 있고 조금 더 길다.
        let low = if who.len() == 1 { 194.0 } else { 168.0 };
        let status = [[8.0, 8.0, 388.0, low], [892.0, 8.0, 1272.0, low]];
        let panels: Vec<[f32; 4]> = who.iter().map(|&i| status[i]).chain([[436.0, 8.0, 844.0, 152.0], [280.0, 656.0, 1000.0, 704.0]]).collect();
        let spot = |pose: Pose, at: Vec3| {
            let ahead = (pose.target - pose.eye).normalize();
            let (right, to) = (ahead.cross(Vec3::Y).normalize(), at - pose.eye);
            let scale = 360.0 / ((pose.lens / 2.0).to_radians().tan() * to.dot(ahead));
            Vec2::new(640.0 + to.dot(right) * scale, 360.0 - to.dot(right.cross(ahead)) * scale)
        };
        let clear = |pose: Pose, at: Vec3| {
            let p = spot(pose, at);
            seen(pose, at) && !panels.iter().any(|&[west, north, east, south]| (west..east).contains(&p.x) && (north..south).contains(&p.y))
        };
        let mut w = crate::boss::tests::arena(Place::Roof, phase as usize, who);
        w.calm = calm;
        let (mut all, mut sagged, mut lost, mut tall, mut jump, mut last) = (0, 0, [0; 5], vec![], [0f32; 2], None);
        for t in 0..3600 {
            w.step([w.bot(0), w.bot(1)]);
            // 이 단계에 머물게 한다.
            let Some(b) = w.level.floor_mut().boss.as_mut().filter(|b| b.awake && b.phase == phase) else { continue };
            b.hp = b.max * (0.96 - phase as f32 / 10.0);
            // 여섯째 단계의 자동 입력은 더미를 돌려주지 못하므로 줄이 처지게 이따금 흔든다.
            if phase > 0 && t % 600 == 300 {
                b.daze(70);
            }
            let (boss, pose) = (b.pos, w.cameras[who[0]].pose());
            let (eye, speed): (Vec3, Vec3) = last.unwrap_or((pose.eye, Vec3::ZERO));
            let now = pose.eye - eye;
            if last.is_some() {
                jump = [jump[0].max(now.length()), jump[1].max((now - speed).length())];
            }
            last = Some((pose.eye, now));
            let bodies: Vec<[Vec3; 2]> = who.iter().map(|&i| [-RADIUS, 1.1].map(|y| at(&w, i) + Vec3::Y * y)).collect();
            let knots = w.level.floor.as_ref().unwrap().props.iter().filter(|p| p.kind == PropKind::Plate && p.hp > 0.0).map(|p| p.pos);
            let knot = knots.into_iter().find(|k| w.cameras[who[0]].tied == Some(*k));
            let hid = [![2.0, -1.5].iter().all(|&y| clear(pose, boss + Vec3::Y * y)), !bodies.as_flattened().iter().all(|&p| clear(pose, p)), knot.is_some_and(|k| !clear(pose, k))];
            let any = hid.contains(&true);
            (all, sagged) = (all + 1, sagged + u32::from(knot.is_some()));
            for (n, bad) in [hid[0], hid[1], hid[2], any && knot.is_some(), any].into_iter().enumerate() {
                lost[n] += u32::from(bad);
            }
            tall.extend(bodies.iter().map(|&[feet, head]| spot(pose, feet).distance(spot(pose, head))));
        }
        assert!(all > 3000 && sagged > 300, "{all} {sagged}");
        tall.sort_by(f32::total_cmp);
        (std::array::from_fn(|n| lost[n] as f32 / [all, all, sagged, sagged, all][n] as f32), tall[tall.len() / 2], jump)
    }

    /// 너새와 싸우는 동안 머리부터 발끝까지와 두 사람과 담는 매듭이 상태판과 지도와 보스의 체력에 거의 가리지 않고, 사람은 알아볼 만한 크기로 남는다. 매듭까지 담느라 가장 작을 때는 여섯째 단계의 36px쯤이다. 줄이 처지고 되감겨도 화면은 튀지 않는다.
    #[test]
    fn the_nest_fits_under_the_panels() {
        for (calm, who, phase) in [true, false].into_iter().flat_map(|c| [&[0][..], &[1], &[0, 1]].into_iter().flat_map(move |w| [0, 5].map(|p| (c, w, p)))) {
            let ([boss, people, knot, sagged, any], tall, [step, jolt]) = hidden_in_the_nest(calm, who, phase);
            let part = |v: f32| format!("{:.0}%", v * 100.0);
            println!("적은 흔들림 {calm} {who:?} {}단계: 가려진 때 너새 {} 사람 {} 매듭 {} / 처진 동안 하나라도 {} / 늘 하나라도 {}, 사람의 키 {tall:.0}px, 눈 {step:.2}m {jolt:.2}m", phase + 1, part(boss), part(people), part(knot), part(sagged), part(any));
            // 매듭은 막 떨어질 때 화면 밖에 있어, 미끄러져 가는 동안은 보이지 않는다.
            assert!(boss < if calm { 0.1 } else { 0.05 } && people < 0.05 && knot < 0.2 && any < 0.15, "{calm} {who:?} {phase}");
            assert!(tall > if phase == 0 { 50.0 } else { 30.0 } && step < 1.2 && jolt < 0.6, "{calm} {who:?} {phase}: {tall} {step} {jolt}");
        }
    }

    /// 너새의 무대의 가운데에 선 돌 밑동이 `eye`에서 `head`를 가리는지. `c`는 무대의 가운데다.
    fn drum_hides(c: Vec3, head: Vec3, eye: Vec3) -> bool {
        let (wide, high) = (TOWER[0], crate::garden::nest::DRUM);
        let (from, way) = ((head - c).with_y(0.0), (eye - head).with_y(0.0));
        let part = (-from.dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
        (from + way * part).length() < wide && head.y + (eye.y - head.y) * part < c.y + high
    }

    /// 자동 입력으로 이길 때까지 싸우고 층이 끝나기를 기다리는 동안, 가운데의 돌 밑동이 누군가의 가슴을 가린 틱의 몫. 싸울 때와 이긴 뒤다.
    fn behind_the_drum(calm: bool, who: &[usize]) -> [f32; 2] {
        let mut w = crate::boss::tests::arena(Place::Roof, 0, who);
        w.calm = calm;
        let c = w.level.floor.as_ref().unwrap().stage.center.unwrap();
        let (mut all, mut hid) = ([0; 2], [0; 2]);
        while w.finished.is_none_or(|t| w.since(t) < 2.0) {
            w.step([w.bot(0), w.bot(1)]);
            assert!(w.tick < 60 * 400);
            if w.paused() {
                continue;
            }
            let won = usize::from(w.level.floor.as_ref().unwrap().fighting().is_none());
            let eye = w.cameras[who[0]].eye();
            all[won] += 1;
            hid[won] += u32::from(who.iter().any(|&i| drum_hides(c, at(&w, i) + Vec3::Y * 0.3, eye)));
        }
        std::array::from_fn(|n| hid[n] as f32 / all[n] as f32)
    }

    #[test]
    fn the_middle_never_hides_people_for_long() {
        for (calm, who) in [false, true].into_iter().flat_map(|c| [&[0][..], &[1], &[0, 1]].map(|w| (c, w))) {
            let [fight, won] = behind_the_drum(calm, who);
            println!("적은 흔들림 {calm} {who:?} 밑동에 가린 때: 싸우는 동안 {:.1}%, 이긴 뒤 {:.1}%", fight * 100.0, won * 100.0);
            assert!(fight < 0.05 && won < 0.05, "{calm} {who:?}");
        }
    }

    /// 돌지 않는 화면에서도, 어디서 이기든 두 사람과 떨어지는 상이 가운데의 권양대에 가리지 않고 화면에 든다.
    #[test]
    fn a_calm_win_shows_both_and_the_prize() {
        for n in 0..12 {
            let mut w = crate::boss::tests::arena(Place::Roof, 9, &[0, 1]);
            w.calm = true;
            let c = w.level.floor.as_ref().unwrap().stage.center.unwrap();
            let round = |k: f32, r: f32| c + Quat::from_rotation_y(k * std::f32::consts::TAU / 12.0) * Vec3::X * r;
            let [a, b] = [round(n as f32, 9.0), round(n as f32 + 2.0, 6.0)];
            put(&mut w, 0, a.x, 0.0, a.z);
            put(&mut w, 1, b.x, 0.0, b.z);
            w.level.floor_mut().boss.as_mut().unwrap().hp = 0.0;
            while w.level.floor.as_ref().unwrap().sign.as_ref().is_none_or(|s| s.ticks < 60) {
                w.step([IDLE; 2]);
                assert!(w.tick < 1200);
            }
            let sign = w.level.floor.as_ref().unwrap().sign.as_ref().unwrap();
            let pose = w.cameras[0].pose();
            for spot in [at(&w, 0), at(&w, 1), sign.pos.with_y(sign.foot + 1.0)] {
                assert!(pose.frames(spot), "{n} 화면 밖 {}", spot - c);
                let (from, to) = ((pose.eye - c).with_y(0.0), (spot - pose.eye).with_y(0.0));
                let near = (-from.dot(to) / to.length_squared()).clamp(0.0, 1.0);
                assert!((from + to * near).length() > TOWER[0], "{n} 권양대에 가렸다 {}", spot - c);
            }
        }
    }

    /// 두 매듭의 한가운데에서 옆으로 비켜 다녀도 담던 매듭을 지키고, 다른 매듭으로 다가가면 옮긴다.
    #[test]
    fn the_nest_keeps_its_knot_while_people_dodge() {
        let mut w = crate::boss::tests::arena(Place::Roof, 0, &[0]);
        w.calm = true;
        let c = w.level.floor.as_ref().unwrap().stage.center.unwrap();
        let feet = columns(c);
        let middle = c + (feet[0].midpoint(feet[1]) - c).normalize() * 10.0;
        let across = (feet[1] - feet[0]).normalize();
        put(&mut w, 0, middle.x, 0.0, middle.z);
        (0..10).for_each(|_| w.step([IDLE; 2]));
        let hold = |w: &mut World, at: Vec3| {
            put(w, 0, at.x, 0.0, at.z);
            let b = w.level.floor_mut().boss.as_mut().unwrap();
            (b.hp, b.dazed) = (b.max * 0.97, 30);
            w.step([IDLE; 2]);
            w.cameras[0].tied
        };
        let first = hold(&mut w, middle);
        let first = first.or_else(|| hold(&mut w, middle)).expect("줄이 처졌다");
        for t in 0..200 {
            let side = if t / 20 % 2 == 0 { 1.5 } else { -1.5 };
            assert_eq!(hold(&mut w, middle + across * side), Some(first), "{t}");
        }
        let other = if first.distance(feet[0]) < first.distance(feet[1]) { feet[1] } else { feet[0] };
        let now = hold(&mut w, other.lerp(c, 0.3)).unwrap();
        assert!((now - other).with_y(0.0).length() < 0.1);
    }

    /// 흔들림이 적은 설정에서 너새의 무대만 제 화면을 쓴다. 다른 둥근 무대는 그대로 높은 데서 내려다보고, 어느 쪽도 시야가 바뀌지 않는다.
    #[test]
    fn calm_lays_only_the_nest_down() {
        for (place, shot) in [(Place::Roof, NEST), (Place::Garden, TILTED), (Place::Clock, TILTED)] {
            let mut w = crate::boss::tests::arena(place, 0, &[0, 1]);
            w.calm = true;
            assert!(w.level.floor.as_ref().unwrap().stage.center.is_some(), "{place:?}");
            (0..600).for_each(|_| w.step([w.bot(0), w.bot(1)]));
            let lens = w.cameras[0].pose().lens;
            assert_eq!(lens, shot.lens, "{place:?}");
            for t in 0..900 {
                w.step([w.bot(0), w.bot(1)]);
                let pose = w.cameras[0].pose();
                assert_eq!(pose.lens, lens, "{place:?} {t}");
                if t > 300 && w.level.floor.as_ref().unwrap().fighting().is_some() {
                    let to = pose.eye - (pose.target - Vec3::Y * if shot.ahead < 0.0 { shot.aim } else { 0.0 });
                    assert!((to.y.atan2(to.with_y(0.0).length()) - shot.pitch()).abs() < 0.02, "{place:?} {t}");
                }
            }
        }
    }

    /// 다섯 방을 지나는 동안 늘 구역의 화면을 쓴다. 보스 무대의 화면은 너새의 무대에서만 나온다.
    #[test]
    fn the_village_never_borrows_the_duel() {
        let mut w = World::new(Level::of(Place::Roof));
        (0..2).for_each(|i| w.join(i));
        let mut done = false;
        for t in 0..60 * 600 {
            w.step([w.bot(0), w.bot(1)]);
            done |= w.place() == Place::Roof && w.level.floor.as_ref().unwrap().visited.iter().all(|v| *v) && w.finished.is_some();
            // 활주는 한 화면을 제 눈으로 비춘다.
            assert!(w.trip().is_some() || w.place() != Place::Roof || crate::garden::nest::here(&w) || w.cameras.iter().all(|c| c.view.is_some()), "{t} {} {}", at(&w, 0), at(&w, 1));
        }
        assert!(done, "끝까지 가지 못했다");
    }

    /// 흔들림이 적은 설정에서는 시야가 늘 같고, 바뀔 때 더 천천히 옮긴다.
    #[test]
    fn calm_keeps_the_lens_and_moves_slower() {
        let left = [false, true].map(|calm| {
            let mut w = world(1, &[(-40.0, 0.0, View::behind(Vec3::X)), (0.0, 80.0, View::climb(Vec3::NEG_Z))]);
            w.calm = calm;
            put(&mut w, 0, -1.0, 0.0, 0.0);
            run(&mut w, 60, [IDLE; 2]);
            put(&mut w, 0, 2.0, 0.0, 0.0);
            w.step([IDLE; 2]);
            assert!(!calm || w.cameras[0].pose.lens == LENS);
            w.cameras[0].swing.left
        });
        assert!(left[1] > left[0] + 20, "{left:?}");
    }

    /// 층이 기울이라고 하면 화면만 천천히 기울고 스틱의 방향은 그대로다. 흔들림이 적은 설정에서는 기울지 않는다.
    #[test]
    fn a_bank_tilts_the_picture_but_not_the_stick() {
        for calm in [false, true] {
            let mut w = world(2, &[(-40.0, 80.0, View::behind(Vec3::X))]);
            w.calm = calm;
            put(&mut w, 0, 0.0, 0.0, 0.0);
            put(&mut w, 1, 0.0, 0.0, 6.0);
            run(&mut w, 60, [IDLE; 2]);
            w.level.floor_mut().bank = [0.15, -9.0];
            for t in 0..120 {
                let before = w.cameras[0].pose;
                w.step([IDLE; 2]);
                assert!((w.cameras[0].pose.roll - before.roll).abs() < 0.02 && w.cameras[0].heading == Vec3::X, "{t}");
            }
            let [a, b] = w.cameras.map(|c| c.pose);
            assert!(if calm { [a.roll, b.roll] == [0.0; 2] } else { (a.roll - 0.15).abs() < 0.01 && (b.roll + BANK).abs() < 0.01 }, "{} {}", a.roll, b.roll);
            // 위쪽은 오른쪽으로 눕고, 바라보는 쪽과는 늘 직각이다.
            assert!((a.up().dot(Vec3::Z) - a.roll.sin()).abs() < 0.01 && a.up().is_normalized());
        }
    }

    /// 길을 적은 화면은 시간으로 비춰도 고르게 가고, 적지 않은 화면은 천천히 떠나 천천히 멎는다.
    #[test]
    fn a_track_goes_at_an_even_pace() {
        let (eye, look) = ([Vec3::ZERO, Vec3::X * 40.0], [Vec3::NEG_Z, Vec3::new(40.0, 0.0, -1.0)]);
        let at = |view: View, part: f32| view.timed(part).middle().unwrap().eye.x;
        for part in [0.0, 0.1, 0.5, 0.8, 1.0] {
            assert!((at(View::track(eye, look), part) - 40.0 * part).abs() < 1e-3);
        }
        assert!(at(View::glide(eye, look), 0.1) < 2.0 && at(View::glide(eye, look).still(), 0.1) == 20.0 && at(View::track(eye, look).still(), 0.9) == 20.0);
    }

    #[test]
    fn side_view_gathers_people_on_one_plane() {
        let mut w = world(1, &[(-40.0, 80.0, View::side(Vec3::NEG_Z, Vec3::Z * 2.0))]);
        put(&mut w, 0, 0.0, 0.0, 6.0);
        run(&mut w, 2, [IDLE; 2]);
        // 스틱이 20도 어긋나도 깊이는 흐트러지지 않는다.
        let stick = Vec2::from_angle(20f32.to_radians());
        run(&mut w, 200, [Input { stick, ..IDLE }, IDLE]);
        assert!(at(&w, 0).x > 15.0 && (at(&w, 0).z - 2.0).abs() < 0.3, "{}", at(&w, 0));
        assert!((pose(&w, 0)[0].z - 2.0 - SECTION.back * SIDE).abs() < 0.01);
    }

    /// 옆에서 보는 곳에서는 사람이 비킬 수 없으므로 적도 공도 깊이로 움직이지 않는다.
    #[test]
    fn everything_in_a_side_view_stays_on_the_plane() {
        use crate::level::EnemyKind;
        let mut w = world(1, &[(-40.0, 80.0, View::side(Vec3::NEG_Z, Vec3::ZERO))]);
        put(&mut w, 0, 0.0, 0.0, 0.0);
        w.level.add_enemy(EnemyKind::Spiky, Vec3::new(30.0, 0.6, 0.0), Vec3::Z);
        w.level.add_enemy(EnemyKind::Chaser, Vec3::new(5.0, 0.6, 0.0), Vec3::Z);
        w.lull(1);
        w.level.enemies[1].alive = false;
        run(&mut w, 30, [IDLE; 2]);
        w.level.enemies[1].ball.as_mut().unwrap().roll = Some(Vec3::new(1.0, 0.0, 1.0).normalize());
        for t in 0..60 {
            w.step([IDLE; 2]);
            assert!(w.level.enemies.iter().all(|e| e.pos.z.abs() < 0.01), "{t}");
        }
        assert!(w.level.enemies[1].pos.x > 15.0);
    }

    #[test]
    fn camera_leads_a_run_and_a_long_fall() {
        let mut w = world(1, &[(-40.0, 80.0, View::side(Vec3::NEG_Z, Vec3::ZERO))]);
        put(&mut w, 0, -20.0, 0.0, 0.0);
        run(&mut w, 200, [Input { stick: Vec2::X, ..IDLE }, IDLE]);
        let ahead = pose(&w, 0)[1].x - at(&w, 0).x;
        assert!((4.0..=LEAD).contains(&ahead), "{ahead}");
        // 평범한 점프에는 밑을 비추지 않고, 오래 떨어지면 몸보다 아래를 비춘다.
        put(&mut w, 0, 0.0, 0.0, 0.0);
        run(&mut w, 60, [IDLE; 2]);
        for _ in 0..70 {
            w.step([Input { jump: true, ..IDLE }, IDLE]);
            assert!(w.cameras[0].lead.y == 0.0);
        }
        put(&mut w, 0, 0.0, 50.0, 0.0);
        w.cameras[0].cut = true;
        run(&mut w, 80, [IDLE; 2]);
        assert!(at(&w, 0).y > 5.0 && pose(&w, 0)[1].y < at(&w, 0).y - 1.0, "{} {}", pose(&w, 0)[1], at(&w, 0));
    }

    #[test]
    fn every_zone_is_seen_from_close_behind() {
        let kinds = [View::far(Vec3::NEG_Z, 27.0, 8.0, 5.0), View::fixed(Vec3::new(0.0, 9.0, 15.0), Vec3::ZERO), View::top(Vec3::X), View::tilted(Vec3::X), View::orbit(Vec3::ZERO), View::behind(Vec3::X)];
        for (view, calm) in kinds.into_iter().flat_map(|v| [(v, false), (v, true)]) {
            let mut w = world(1, &[(-40.0, 80.0, view)]);
            w.calm = calm;
            let shot = w.view(0).unwrap().shot().unwrap();
            assert!((CLOSE[0] - 0.01..=CLOSE[2] + 0.01).contains(&shot.back.hypot(shot.up)) && shot.solid, "{shot:?}");
            assert_eq!(w.view(0).unwrap().dir(Vec3::X * 9.0), view.dir(Vec3::X * 9.0));
        }
        // 층마다 제 화면을 지키겠다고 적지 않은 구역은 모두 가까이에서, 적은 구역은 적은 그대로 본다.
        for place in PLACES.into_iter().chain([Place::Roof, Place::Well, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple, Place::Summit]) {
            let w = World::new(Level::of(place));
            for (n, zone) in w.level.floor.as_ref().unwrap().zones.iter().enumerate() {
                let (view, shown) = (zone.view, w.view(n).unwrap());
                match (zone.act, shown) {
                    (Act::Near, View::Chase { shot, .. }) => {
                        let own = shot.ahead < 0.0 || shot.aim < -4.0;
                        assert!(own && shown == view || shot.solid && shot.back.hypot(shot.up) <= CLOSE[2] + 0.01, "{place:?} {n} {shot:?}");
                    }
                    (Act::Near, _) => assert!(place == Place::Shop || matches!(view, View::Side { .. }), "{place:?} {n}"),
                    _ => assert_eq!(shown, view, "{place:?} {n}"),
                }
            }
        }
        // 앞이 보여야 하는 화면은 그대로다.
        for view in [View::front(Vec3::X), View::fall(Vec3::X)] {
            assert_eq!(world(1, &[(-40.0, 80.0, view)]).view(0), Some(view));
        }
    }

    /// 제 화면을 지키는 구역은 적은 거리와 각도 그대로이고, 둘러보다 손을 떼면 그 화면으로 돌아온다.
    #[test]
    fn kept_shots_stay_as_written() {
        for view in kinds() {
            let mut w = world(1, &[]);
            w.level.shot(Vec3::new(-40.0, -20.0, -SOUTH), Vec3::new(80.0, 60.0, SOUTH), view);
            assert_eq!(w.view(0), Some(view));
            w.calm = true;
            assert_eq!(w.view(0).unwrap().dir(Vec3::X * 9.0), view.dir(Vec3::X * 9.0));
            assert!(w.view(0).unwrap().shot().map_or_else(|| w.view(0).unwrap().middle().unwrap().lens, |s| s.lens) == LENS);
        }
        let mut w = world(1, &[]);
        w.level.shot(Vec3::new(-40.0, -20.0, -SOUTH), Vec3::new(80.0, 60.0, SOUTH), View::top(Vec3::NEG_Z));
        put(&mut w, 0, 20.0, 0.0, 0.0);
        run(&mut w, 120, [IDLE; 2]);
        let off = pose(&w, 0)[0] - at(&w, 0);
        assert!((off - Vec3::new(0.0, TOP.up, TOP.back)).length() < 0.1, "{off}");
        run(&mut w, 20, [Input { look: Vec2::X * 0.05, ..IDLE }, IDLE]);
        assert!(w.cameras[0].dir.x > 0.8);
        run(&mut w, BACK_TO_FOE + 120, [IDLE; 2]);
        assert!(w.cameras[0].free.is_none() && w.cameras[0].dir.dot(Vec3::NEG_Z) > 0.99, "{}", w.cameras[0].dir);
    }

    /// 눈은 사람이 간 만큼만 미끄러지고 스틱의 방향은 한 번도 돌지 않는다. 길을 벗어나도 사람은 나눈 화면의 가운데에 남는다.
    #[test]
    fn the_sliding_eye_follows_the_run() {
        for calm in [false, true] {
            let mut w = world(2, &[]);
            w.level.shot(Vec3::new(-40.0, -20.0, -SOUTH), Vec3::new(80.0, 60.0, SOUTH), track());
            w.calm = calm;
            put(&mut w, 0, -20.0, 0.0, 0.0);
            w.cut_cameras();
            let mut old = pose(&w, 0)[0];
            assert_eq!(old.x, if calm { 5.0 } else { -10.0 });
            for t in 0..280 {
                w.step([Input { stick: Vec2::X, ..IDLE }, IDLE]);
                let [eye, target] = pose(&w, 0);
                assert!((0.0..0.5).contains(&(eye.x - old.x)) && w.cameras[0].heading.distance(Vec3::NEG_Z) < 1e-5, "{t} {eye} {}", w.cameras[0].heading);
                let (ahead, to) = ((target - eye).normalize(), at(&w, 0) - eye);
                let side = to.dot(ahead.cross(Vec3::Y).normalize()) / to.dot(ahead);
                assert!(side.abs() < (LENS / 2.0).to_radians().tan() * 1.1 && seen(w.cameras[0].pose(), at(&w, 0)), "{t} {side} {}", at(&w, 0));
                old = eye;
            }
            assert!(at(&w, 0).x > 20.0 && old.x == if calm { 5.0 } else { 20.0 }, "{old} {}", at(&w, 0));
        }
        let turning = View::rail([Vec3::ZERO, Vec3::X * 30.0], [Vec3::Z * 15.0, Vec3::new(45.0, 0.0, 0.0)], [Vec3::ZERO, Vec3::X * 30.0]);
        assert!(track().steady() && !turning.steady());
    }

    /// 함께 보는 구역은 둘이 다 들어서면 합치고 넉넉히 벗어나면 나눈다. 그때도, 한 사람이 떨어져 되돌아와도 화면은 튀지 않는다.
    #[test]
    fn a_shared_box_joins_and_parts_without_a_jump() {
        let wide = View::climb(Vec3::X);
        for calm in [false, true] {
            let mut w = world(2, &[]);
            w.calm = calm;
            w.level.both(Vec3::new(0.0, -20.0, -SOUTH), Vec3::new(30.0, 60.0, SOUTH), wide);
            w.level.zone(Vec3::new(-40.0, -20.0, -SOUTH), Vec3::new(80.0, 60.0, SOUTH), View::behind(Vec3::NEG_Z));
            let walk = |w: &mut World, x: [f32; 2]| {
                (0..2).for_each(|i| put(w, i, x[i], 0.0, i as f32 * 4.0));
                w.step([IDLE; 2]);
                for i in 0..2 {
                    let (new, old) = (w.cameras[i].pose, w.prev_cameras[i].pose);
                    let turned = (new.target - new.eye).angle_between(old.target - old.eye);
                    assert!(new.eye.distance(old.eye) < 1.7 && turned < 0.125, "{calm} {i} {x:?} {} {turned}", new.eye.distance(old.eye));
                }
            };
            // 혼자 들어선 동안에는 저마다 본다.
            (0..150).for_each(|_| walk(&mut w, [10.0, -10.0]));
            assert!(!w.one_screen && w.cameras[0].view == w.view(0) && w.cameras[1].view == w.view(1));
            (0..150).for_each(|t| walk(&mut w, [10.0, -10.0 + t as f32 * 0.1]));
            assert!(w.one_screen);
            (0..200).for_each(|_| walk(&mut w, [28.0, 2.0]));
            assert!(pose(&w, 0)[0].distance(pose(&w, 1)[0]) < 0.1 && (0..2).all(|i| seen(w.cameras[0].pose(), at(&w, i))));
            // 경계 밖으로 조금 나가서는 나뉘지 않는다.
            (0..60).for_each(|t| walk(&mut w, [28.0, if t / 6 % 2 == 0 { 2.0 } else { -4.0 }]));
            assert!(w.one_screen);
            (0..200).for_each(|t| walk(&mut w, [28.0, 2.0 - t as f32 * 0.1]));
            assert!(!w.one_screen && w.cameras[1].view == w.view(1) && w.cameras[0].view == w.view(0));
            // 혼자 남으면 적은 화면 그대로다.
            w.leave(1);
            run(&mut w, 240, [IDLE; 2]);
            assert!(!w.one_screen && (at(&w, 0).x - pose(&w, 0)[0].x - CLIMB.back).abs() < 0.1);
        }
    }

    /// 흔들림이 적은 설정에서는 제 화면을 지키는 구역에 들고 날 때 섞지 않고 자르되, 누르던 쪽으로 계속 간다.
    #[test]
    fn calm_cuts_into_kept_shots() {
        for (act, cuts) in [(Act::Keep, true), (Act::Near, false)] {
            let mut w = world(1, &[(-40.0, 0.0, View::behind(Vec3::X)), (0.0, 20.0, View::top(Vec3::NEG_Z)), (20.0, 80.0, View::behind(Vec3::X))]);
            w.level.floor_mut().zones[1].act = act;
            w.calm = true;
            put(&mut w, 0, -6.0, 0.0, 0.0);
            run(&mut w, 5, [IDLE; 2]);
            let mut turns = 0;
            for t in 0..260 {
                let zone = w.cameras[0].zone;
                w.step([Input { stick: Vec2::Y, ..IDLE }, IDLE]);
                assert!(w.cameras[0].heading.dot(Vec3::X) > 0.999, "{t}");
                if zone != w.cameras[0].zone {
                    turns += 1;
                    assert_eq!((w.cameras[0].swing.left == 0, w.prev_cameras[0].pose == w.cameras[0].pose), (cuts, cuts), "{t}");
                }
                assert_eq!(w.cameras[0].pose.lens, LENS);
            }
            assert_eq!(turns, 2);
        }
    }

    /// 방의 첫인상은 움직이는 눈이면 온 화면에 한 번만 나오고, 시간을 따라 미끄러지다가 둘로 갈라진다.
    #[test]
    fn a_gliding_opening_fills_one_screen() {
        for calm in [false, true] {
            let mut w = world(0, &[(-40.0, 80.0, View::behind(Vec3::X))]);
            let eye = [Vec3::new(0.0, 30.0, 18.0), Vec3::new(4.0, 8.0, 12.0)];
            w.level.floor_mut().reveals.push((0, View::glide(eye, [Vec3::X * 20.0; 2])));
            w.calm = calm;
            (0..2).for_each(|i| w.join(i));
            w.cut_cameras();
            assert_eq!(w.one_screen, !calm);
            let mut shown = 0;
            for t in 0..260 {
                w.step([IDLE; 2]);
                shown += u32::from(w.one_screen);
                for i in 0..2 {
                    let gone = w.cameras[i].eye().distance(w.prev_cameras[i].eye());
                    assert!(gone < 1.7 && (!calm || gone < 0.01), "{t} {gone}");
                }
                assert!(!w.one_screen || pose(&w, 0) == pose(&w, 1));
                if t == REVEAL[1] - 4 {
                    assert!(calm || pose(&w, 0)[0].distance(eye[1]) < 0.1, "{}", pose(&w, 0)[0]);
                }
            }
            assert_eq!(shown, if calm { 0 } else { REVEAL[1] - 2 });
        }
    }

    /// 장치가 열리는 순간을 놀이를 멈추지 않고 비춘다. 걸어도 끊기지 않고, 눈을 떼면 위험할 때는 예전처럼 멈추고 비춘다.
    #[test]
    fn a_live_moment_never_stops_the_play() {
        use crate::level::{EnemyKind, SwitchKind};
        let stage = |ready: &dyn Fn(&mut World)| {
            let mut w = world(2, &[(-40.0, 80.0, View::behind(Vec3::X))]);
            w.level.switch(SwitchKind::Target, 0, Vec3::new(40.0, 3.0, 0.0));
            w.level.shut(40.0, 0);
            w.level.beat(0, 80, View::glide([Vec3::new(-24.0, 10.0, -4.0), Vec3::new(-18.0, 8.0, -4.0)], [Vec3::X * 38.0; 2]));
            (0..2).for_each(|i| put(&mut w, i, 0.0, 0.0, i as f32 * 3.0 - 8.0));
            run(&mut w, 60, [IDLE; 2]);
            ready(&mut w);
            w.level.switches[0].on_until = u32::MAX;
            w
        };
        let mut w = stage(&|_| {});
        let (mut shown, mut paused) = (0, false);
        for _ in 0..200 {
            w.step([Input { stick: Vec2::Y, ..IDLE }, IDLE]);
            shown += u32::from(w.reveal.is_some());
            assert!(w.one_screen == w.reveal.is_some() && w.cameras[0].heading.dot(Vec3::X) > 0.999);
            paused |= w.paused();
        }
        assert!(!paused && shown == 79 && at(&w, 0).x > 20.0 && w.level.gates[0].t == 1.0, "{paused} {shown}");
        // 적이 곁에 있거나, 동료가 떠 있거나, 흔들림이 적은 설정이다.
        let near = |w: &mut World| w.level.add_enemy(EnemyKind::Spiky, Vec3::new(6.0, 0.6, 0.0), Vec3::Z);
        let falling = |w: &mut World| put(w, 1, 0.0, 9.0, -5.0);
        for ready in [&near as &dyn Fn(&mut World), &falling, &|w| w.calm = true] {
            let mut w = stage(ready);
            let mut paused = false;
            for _ in 0..60 {
                w.step([IDLE; 2]);
                assert!(w.reveal.is_none());
                paused |= w.paused();
            }
            assert!(paused);
        }
    }

    /// 둘러본 쪽은 구역이 바뀌어도 지키고 스틱도 그쪽을 따르며, 되돌리면 구역의 방향으로 돌아온다.
    #[test]
    fn looking_around_holds_until_centered() {
        let mut w = world(1, &[(-40.0, 0.0, View::behind(Vec3::X)), (0.0, 80.0, View::follow(Vec3::NEG_Z))]);
        put(&mut w, 0, -4.0, 0.0, 0.0);
        run(&mut w, 30, [IDLE; 2]);
        // 오른쪽으로 90도. 동쪽을 보다가 남쪽을 본다.
        run(&mut w, 30, [Input { look: Vec2::new(std::f32::consts::FRAC_PI_2 / 30.0, 0.0), ..IDLE }, IDLE]);
        assert!(w.cameras[0].dir.dot(Vec3::Z) > 0.999 && at(&w, 0).z - pose(&w, 0)[0].z > 4.0);
        put(&mut w, 0, 4.0, 0.0, 0.0);
        run(&mut w, 120, [IDLE; 2]);
        assert!(w.cameras[0].dir.dot(Vec3::Z) > 0.999 && w.cameras[0].zone == Some(1));
        run(&mut w, 30, [Input { stick: Vec2::Y, ..IDLE }, IDLE]);
        assert!(at(&w, 0).z > 1.0 && (at(&w, 0).x - 4.0).abs() < 0.1, "{}", at(&w, 0));
        run(&mut w, 120, [Input { center: true, ..IDLE }, IDLE]);
        assert!(w.cameras[0].dir.dot(Vec3::NEG_Z) > 0.99, "{}", w.cameras[0].dir);
        // 옆에서 보는 방에서도 등 뒤까지 돌아가고, 몸은 단면을 벗어나지 않는다.
        let mut s = world(1, &[(-40.0, 80.0, View::side(Vec3::NEG_Z, Vec3::ZERO))]);
        run(&mut s, 60, [IDLE; 2]);
        run(&mut s, 60, [Input { look: Vec2::X * 0.05, ..IDLE }, IDLE]);
        run(&mut s, 60, [Input { stick: Vec2::Y, ..IDLE }, IDLE]);
        assert!(s.cameras[0].dir.x > 0.98 && at(&s, 0).z.abs() < 0.1 && at(&s, 0).x > 5.0, "{} {}", s.cameras[0].dir, at(&s, 0));
        assert!((4.0..8.0).contains(&pose(&s, 0)[0].distance(at(&s, 0))), "{:?} {}", pose(&s, 0), at(&s, 0));
        // 살짝 건드린 것으로는 풀리지 않고, 한 번 톡 눌러도 고개까지 바로 돌아온다.
        run(&mut w, 60, [IDLE; 2]);
        run(&mut w, 1, [Input { look: Vec2::new(0.02, 0.0), ..IDLE }, IDLE]);
        assert!(w.cameras[0].free.is_none());
        run(&mut w, 10, [Input { look: Vec2::new(0.05, -0.05), ..IDLE }, IDLE]);
        assert!(w.cameras[0].free.is_some() && w.cameras[0].tip > 0.3);
        run(&mut w, 1, [Input { center: true, ..IDLE }, IDLE]);
        run(&mut w, 60, [IDLE; 2]);
        assert!(w.cameras[0].free.is_none() && w.cameras[0].tip.abs() < 0.01);
        // 문을 지난 틱과, 움직이지 않는 상점의 화면에서는 돌지 않는다.
        w.players[0].as_mut().unwrap().held.look = Vec2::X;
        w.cut_cameras();
        assert!(w.cameras[0].free.is_none());
        let mut shop = World::new(Level::of(Place::Shop));
        shop.join(0);
        run(&mut shop, 40, [Input { look: Vec2::splat(0.05), ..IDLE }, IDLE]);
        assert!(shop.cameras[0].free.is_none() && shop.cameras[0].tip == 0.0);
        // 위아래로 끝까지 돌려도 뒤집히지 않고 몸이 화면에 남는다.
        for y in [-0.05, 0.05] {
            run(&mut w, 200, [Input { look: Vec2::Y * y, ..IDLE }, IDLE]);
            assert!(seen(w.cameras[0].pose(), at(&w, 0)) && w.cameras[0].pose.eye.y > 0.0, "{y} {:?}", w.cameras[0].pose);
        }
    }
}

/// 방마다 화면이 길을 어떻게 비추는지 잰다. `cargo test --release -p sim views_report -- --ignored --nocapture`
#[cfg(test)]
pub(crate) mod report {
    use super::*;
    use crate::castle::PLACES;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Tally {
        ticks: u32,
        /// 화면의 앞으로, 옆으로, 화면 쪽으로, 내려다보며 간 거리.
        way: [f32; 4],
        /// 가려진, 화면 밖으로 나간, 벽 속에 든 틱과 그 처음.
        bad: [u32; 3],
        first: [Option<(u32, Vec3)>; 3],
    }

    pub(crate) fn sees([eye, target]: [Vec3; 2], lens: f32, aspect: f32, at: Vec3) -> bool {
        let ahead = (target - eye).normalize();
        let right = ahead.cross(Vec3::Y).normalize();
        let to = at - eye;
        let half = (lens / 2.0).to_radians().tan() * (1.1 / aspect).max(1.0);
        let (deep, x, y) = (to.dot(ahead), to.dot(right), to.dot(right.cross(ahead)));
        deep > 0.1 && (x / deep).abs() < half * aspect && (y / deep).abs() < half
    }

    #[test]
    #[ignore = "재는 것이라 확인하지 않는다"]
    fn views_report() {
        let only = std::env::var("PLACE").ok();
        // 새 방 둘은 정원을 지나며 재므로 따로 적을 때만 연다.
        for place in PLACES.into_iter().chain([Place::Rooms, Place::Roof]).filter(|p| only.as_ref().map_or(*p != Place::Rooms, |o| *o == format!("{p:?}"))) {
            let mut w = World::new(Level::of(place));
            if matches!(place, Place::Heart | Place::Throne) {
                [crate::rpg::GUST, crate::rpg::FLAME, crate::rpg::TIDE].into_iter().for_each(|n| w.party.own(n));
            }
            (0..2).for_each(|i| w.join(i));
            let mut rooms: BTreeMap<(String, usize), Tally> = BTreeMap::new();
            while w.time() < 60 * 900 && (w.place() == place || place == Place::Garden && w.place() == Place::Rooms) && w.finished.is_none_or(|_| !matches!(place, Place::Throne | Place::Rooms)) {
                w.step([w.bot(0), w.bot(1)]);
                if w.paused() {
                    continue;
                }
                for (i, p) in w.players.iter().enumerate() {
                    let Some(p) = p.as_ref().filter(|p| p.active()) else { continue };
                    let room = w.level.floor.as_ref().map_or(0, |f| f.room(p.pos));
                    let tally = rooms.entry((format!("{:?}", w.place()), room)).or_default();
                    let c = &w.cameras[i];
                    let (eye, look) = (c.eye(), c.target() - c.eye());
                    let (ahead, step) = (look.with_y(0.0).normalize_or_zero(), (p.pos - p.prev_pos).with_y(0.0));
                    let (along, side) = (step.dot(ahead), step.dot(ahead.cross(Vec3::Y)));
                    tally.ticks += 1;
                    if step.length() < 1.0 {
                        let kind = if -look.y > look.length() * 0.77 { 3 } else if side.abs() > along.abs() { 1 } else if along > 0.0 { 0 } else { 2 };
                        tally.way[kind] += step.length();
                    }
                    let shown = || w.level.blocks.iter().filter(|b| b.solid() && !matches!(b.look, Look::Unseen | Look::Low(_) | Look::Barrier | Look::Ball(_)));
                    let head = p.pos + Vec3::Y * 0.5;
                    // 위아래로 나누면 그리는 쪽에서 렌즈를 좁힌다.
                    let (aspect, narrow) = if w.one_screen { (1280.0 / 720.0, 1.0) } else if w.stacked() { (1280.0 / 357.0, 0.63) } else { (637.0 / 720.0, 1.0) };
                    let bad = [
                        shown().any(|b| b.ray(head, eye - head).is_some_and(|(t, _)| t < 1.0)),
                        !sees([eye, c.target()], c.pose().lens * narrow, aspect, p.pos),
                        shown().any(|b| b.push_out(eye, 0.05).is_some()),
                    ];
                    for (n, bad) in bad.into_iter().enumerate().filter(|b| b.1) {
                        tally.bad[n] += u32::from(bad);
                        tally.first[n].get_or_insert((w.tick, p.pos));
                    }
                }
            }
            for ((place, room), t) in rooms {
                let all = t.way.iter().sum::<f32>().max(1.0);
                let [ahead, side, toward, map] = t.way.map(|d| d / all * 100.0);
                let first = t.first.map(|f| f.map_or("-".into(), |(tick, at)| format!("{tick}@{:.0},{:.0},{:.0}", at.x, at.y, at.z)));
                println!("{place:7} {room} {all:5.0}m 앞 {ahead:3.0}% 옆 {side:3.0}% 마주 {toward:3.0}% 위 {map:3.0}% | {:6}틱 가림 {:5} ({}) 밖 {:5} ({}) 벽속 {:4} ({})", t.ticks, t.bad[0], first[0], t.bad[1], first[1], t.bad[2], first[2]);
            }
        }
    }
}
