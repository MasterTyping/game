//! 4층을 이기고 돌아온 마당의 밥상. 두 사람이 모두에게 털어놓는다. 말과, 말 없이 흐르는 틱과, 컷과, 사람이 움직이는 것을 여기에 모은다. 꺼내는 때는 `well::step`이 정한다.
//!
//! 마지막 말은 날이 밝고 덮개가 열린 다음에 그렝이가 한다(`chat.rs`의 첫 이야기).

use glam::Vec3;

use crate::castle::Place;
use crate::folk::{Pose, Who};
use crate::story::Speaker::{Boss, One, Seogi, Two};
use crate::story::{Line, Scene, cry, say};
use crate::well::{AXIS, SEAT, SEATED, TABLE};
use crate::{RADIUS, World};

use super::tale::Frame;

const NEOSAE: crate::story::Speaker = Boss(Place::Roof);
const DANGMOK: crate::story::Speaker = Boss(Place::Belfry);

pub(crate) const SUPPER: &[Line] = &[
    cry(NEOSAE, "...등을 바꿔 찼네. 다 들었구나."),
    cry(One, "몰래 올라갔습니다. 내가 가자고 했습니다. ...무거웠습니다."),
    say(DANGMOK, "여섯. 맞다."),
    cry(NEOSAE, "이 미련한 것들아. 나를 깨웠어야지. 날개는 뒀다 뭐 해."),
    say(Two, "알고 깨우셨습니까."),
    say(Seogi, "네. 어머니가 먼저였어요. 물으셨으면 말했을 거예요."),
    say(Two, "돌은 놓지 말지요. 살고 싶습니다. 부끄럽지 않습니다."),
    say(DANGMOK, "네 목숨만 걸린 일이 아니다."),
    say(Seogi, "물어보고 올게요. 한 집씩."),
    say(One, "네가 싫다면 안 올린다."),
    cry(Two, "살고 싶다. 저분도 그랬을 거다. ...줄은 내가 잡는다."),
    say(Two, "이번에는 둘 다 알고 올라간다."),
];

/// 허리의 등을 보는 첫 침묵, 밥을 푸고 두 그릇에 손을 대는 침묵, 그 말을 하기 전의 침묵, 마을의 등이 세 번에 나누어 덮이는 밤, 마지막 한 집, 줄을 나누어 잡는 숨.
const LOOKS: u32 = 190;
const SERVES: u32 = 250;
const HUSH: u32 = 100;
pub const NIGHT: u32 = 360;
pub const LAST: u32 = 190;
const BREATH: u32 = 50;
/// 그 밤과 마지막 집이 앞에 오는 대사.
const ASKED: usize = 9;
const COVERED: usize = 10;

/// 대사 앞에 말없이 흐르는 틱.
pub(crate) fn beat(line: usize) -> u32 {
    match line {
        0 => LOOKS,
        1 | 3 => 30,
        4 => SERVES,
        6 => HUSH,
        ASKED => NIGHT,
        COVERED => LAST,
        11 => BREATH,
        _ => 0,
    }
}

/// 마을 끝의 집 앞에 세운 낮은 등의 발. 서기의 어머니의 것이다. 창에서 오른쪽 아래로 보인다.
pub const MOTHER: Vec3 = Vec3::new(AXIS.x + 27.0, -14.0, -71.0);
/// 거기서 서기가 서는 자리.
const BESIDE: Vec3 = Vec3::new(-0.62, 0.0, 0.25);

/// 두 사람이 앉는 걸상과 보는 쪽. 손대지 않은 두 그릇 앞에 마주 앉는다.
pub fn seat(i: usize) -> (Vec3, Vec3) {
    let side = if i == 0 { 1.0 } else { -1.0 };
    (Vec3::new(TABLE.0.x - 2.5, 0.0, TABLE.0.z + SEAT * side), Vec3::NEG_Z * side)
}

/// 대화하는 동안 서기가 서는, 상의 남쪽.
const LISTENS: Vec3 = Vec3::new(25.1, 0.0, TABLE.0.z + SEAT + 0.72);

/// 지금 비출 컷. `wait`는 말이 나오기까지 남은 틱이다.
pub(crate) fn frame(line: usize, wait: u32) -> Frame {
    let v = Vec3::new;
    let cut = |eye: [Vec3; 2], look: [Vec3; 2], lens: [f32; 2], all: u32| Frame { eye, look, lens, all };
    let still = |eye: Vec3, look: Vec3, lens: f32| cut([eye, eye.lerp(look, 0.05)], [look; 2], [lens, lens - 2.0], 420);
    let far = MOTHER + Vec3::Y * 1.15;
    match (line, wait) {
        // 상 하나에 모여 앉은 식구. 두 사람은 아직 아무것도 먹지 않았다.
        (0, 101..) => cut([v(18.6, 2.5, -7.4), v(19.3, 2.25, -7.0)], [v(25.3, 0.8, -3.0); 2], [54.0, 50.0], 110),
        // 서로 바꿔 찬 등.
        (0, 1..) => cut([v(22.2, 1.0, -0.9), v(22.6, 0.95, -1.05)], [v(23.45, 0.70, -2.5); 2], [34.0, 30.0], 110),
        (0, 0) => still(v(24.0, 1.45, -3.15), v(21.8, 1.65, -2.05), 40.0),
        (1, _) => still(v(22.5, 1.38, -4.2), v(23.45, 0.86, -2.45), 42.0),
        (2, _) => still(v(25.1, 1.55, -2.5), v(27.6, 1.20, -5.6), 42.0),
        (3, _) => still(v(23.6, 1.5, -3.3), v(21.75, 1.78, -2.05), 34.0),
        // 장여가 밥을 푸고, 그릇에 처음으로 손이 닿는다.
        (4, 131..) => cut([v(24.3, 1.55, -2.2), v(24.5, 1.5, -2.4)], [v(25.3, 1.0, -4.3); 2], [46.0, 42.0], 120),
        (4, 1..) => cut([v(21.6, 1.55, -3.35), v(21.95, 1.42, -3.4)], [v(23.5, 0.90, -3.5); 2], [44.0, 36.0], 130),
        (4, 0) => still(v(22.5, 1.38, -2.85), v(23.5, 0.86, -4.55), 42.0),
        (5, _) => still(v(24.0, 1.45, -3.5), v(25.1, 1.02, -1.75), 42.0),
        (6, 1..) => cut([v(19.6, 1.75, -6.4), v(20.0, 1.65, -6.1)], [v(24.3, 0.85, -3.3); 2], [46.0, 43.0], 110),
        (6, 0) => still(v(22.7, 1.32, -3.0), v(23.5, 0.92, -4.55), 36.0),
        (7, _) => still(v(25.9, 1.5, -2.7), v(27.6, 1.32, -5.6), 34.0),
        (8, _) => still(v(24.1, 1.4, -3.2), v(25.1, 1.08, -1.75), 34.0),
        // 늘 보던 그 창. 이번에는 비 오는 밤이고, 마을의 등이 하나, 여럿, 거의 모두 덮인다.
        (ASKED, 1..) => cut([v(24.0, 17.2, -16.2), v(24.0, 16.9, -18.6)], [v(25.0, -4.0, -84.0), v(25.0, -7.0, -88.0)], [46.0, 42.0], NIGHT),
        (ASKED, 0) => still(v(22.5, 1.38, -4.2), v(23.45, 0.90, -2.45), 36.0),
        (COVERED, 1..) => cut([far + v(-1.9, 0.35, 2.7), far + v(-1.6, 0.25, 2.3)], [far + v(-0.15, 0.0, 0.0); 2], [40.0, 36.0], LAST),
        (COVERED, 0) => still(v(22.7, 1.32, -3.0), v(23.5, 0.94, -4.55), 34.0),
        // 마주 앉은 둘과 그 사이의 두 그릇.
        _ => cut([v(21.3, 1.35, -3.45), v(21.6, 1.3, -3.47)], [v(24.0, 0.78, -3.5); 2], [58.0, 52.0], 200),
    }
}

/// 말하는 동안 틱마다 부른다. 두 사람을 상에 앉히고, 서기와 장여를 움직인다.
pub(crate) fn perform(w: &mut World) {
    let Some(talk) = w.talk.as_ref().filter(|t| t.scene == Scene::Supper && !t.over()) else { return };
    let (line, wait, speaker) = (talk.at(), talk.wait, talk.line().who);
    let mut cut = false;
    for i in 0..2 {
        let (at, way) = seat(i);
        let Some(p) = &mut w.players[i] else {
            super::shade(w, at, way, Pose::Sit);
            continue;
        };
        if !p.active() || (p.pos - Vec3::Y * RADIUS).distance(at) > 0.1 {
            if !p.active() {
                p.leave_bubble();
                w.heroes[i].recover();
            }
            p.seat(at + Vec3::Y * RADIUS, way);
            cut = true;
        }
        (p.facing, p.ground) = (way, Some(Vec3::Y));
    }
    if cut {
        w.cut_cameras();
    }
    let tick = w.tick;
    for s in &mut w.folk {
        let (feet, look, pose) = match s.who {
            Who::Seogi if line == ASKED || line == COVERED && wait > 0 => (MOTHER + BESIDE, MOTHER, if line == COVERED && wait < LAST - 40 { Pose::Offer } else { Pose::Rest }),
            Who::Seogi => (LISTENS, if line == 5 { seat(1).0 } else { TABLE.0 - Vec3::X * 1.5 }, if speaker == Seogi && wait == 0 { Pose::Talk } else { Pose::Rest }),
            // 밥을 퍼서 두 사람 앞에 놓는다.
            Who::Jangyeo => (SEATED, if line == 4 && wait > 0 { Vec3::new(24.0, 0.0, TABLE.0.z) } else { SEATED + Vec3::Z }, if line == 4 && wait > 0 { Pose::Offer } else { Pose::Sit }),
            _ => continue,
        };
        (s.feet, s.facing) = (feet, (look - feet).with_y(0.0).normalize());
        if s.pose != pose {
            (s.pose, s.since) = (pose, tick);
        }
    }
}

impl World {
    /// 밥상의 밤이 아직 지나지 않았는지. 4층을 이기고 돌아와 마당의 덮개가 열릴 때까지다.
    pub fn night(&self) -> bool {
        self.party.cleared.contains(&Place::Keep) && self.story && (!self.told.contains(&Scene::Supper) || self.supping().is_some())
    }

    /// 밥상에서 지금 몇째 대사이고 그 앞의 침묵이 몇 틱 흘렀는지. 말이 나온 뒤에는 없다.
    pub fn supping(&self) -> Option<(usize, Option<u32>)> {
        self.talk.as_ref().filter(|t| t.scene == Scene::Supper).map(|t| (t.at(), (t.wait > 0).then(|| beat(t.at()) - t.wait)))
    }

    /// 창밖의 마을을 내다보는 컷이면 거기서 흐른 틱.
    pub fn asking(&self) -> Option<u32> {
        self.supping().filter(|s| s.0 == ASKED).and_then(|s| s.1)
    }

    /// 마을 끝의 집 앞이면 거기서 흐른 틱.
    pub fn covering(&self) -> Option<u32> {
        self.supping().filter(|s| s.0 == COVERED).and_then(|s| s.1)
    }

    /// 마을의 등이 이미 모두 덮였는지.
    pub fn hooded(&self) -> bool {
        self.told.contains(&Scene::Supper) && self.supping().is_none_or(|s| s.0 >= COVERED || s == (ASKED, None))
    }

    /// 두 사람이 상에 앉아 두 그릇에 손을 얹은 몫.
    pub fn fed(&self) -> f32 {
        let Some((line, age)) = self.supping() else { return 0.0 };
        match (line, age) {
            (..4, _) => 0.0,
            (4, Some(t)) => crate::camera::smooth((t.saturating_sub(SERVES - 120) as f32 / 50.0).min(1.0)),
            _ => 1.0,
        }
    }
}
