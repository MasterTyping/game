//! 두 사람이 남탑에서 손으로 하는 일: 물레를 감고, 놓는 줄을 쥐었다 놓고, 짝의 등에 덮개를 씌우고, 고개를 숙인다.
//! 규칙은 무엇을 하는지만 알려 주고(`Deed`), 손이 닿고 떨어지는 것은 여기서 잇는다. 걷는 다리와 숨은 `Animator`의 것 그대로다.

use glam::{Mat3, Mat4, Quat, Vec3, Vec4};
use sim::{Player, RADIUS, Special};

use crate::anim::{Animator, Look, Skeleton};
use crate::models::instance;
use crate::render::{DRY, Instance, PLAIN};
use crate::shapes::Shape;

/// 지금 하는 일. 자리는 모두 세상의 것이다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Deed {
    /// 눕혀 놓은 손잡이를 두 손으로 쥐고 돌린다. 손잡이의 가운데다. 굴대는 사람의 좌우로 눕는다.
    Crank(Vec3),
    /// 도르래를 두 손으로 양옆에서 들어 올린다. 그 가운데다.
    Lift(Vec3),
    /// 늘어진 줄을 두 손으로 쥔다. 줄이 지나는 한 점이고, 높이는 쓰지 않는다.
    Rope(Vec3),
    /// 쥐던 줄(`Rope`의 점)에서 손을 펴 떼고 그대로 둔다. 펴지지 않는 손은 쥔 모양으로 가슴 앞에 남는다.
    Open(Vec3),
    /// 짝의 등에 덮개를 씌운다. 덮개의 테의 가운데(`Lantern::rim`)다.
    Cover(Vec3),
    /// 말없이 고개를 숙인다.
    Bow,
    /// 굳은 왼손을 볕뉘에게 맡긴다. 그 손목이 놓일 자리다.
    Lend(Vec3),
}

/// 발자리는 규칙이 정한다. 물레의 굴대는 바닥에서 0.9, 손잡이의 팔은 0.16 안이어야 두 손이 한 바퀴를 내내 쥔다.
pub use sim::summit::hoist::{BESIDE, ROPE, WINCH};

/// 손이 닿거나 떨어지는 틱.
const REACH: f32 = 10.0;
/// 덮개의 24틱은 단추를 누른 틱에 시작한다. 손은 덮개가 걸이를 떠나기(`lantern::OVER`의 첫 값) 전에 닿는다.
const SNATCH: f32 = 6.0;
/// 쥐던 줄에서 손을 펴 떼는 틱.
const LOOSEN: f32 = 22.0;
/// 손목에서 쥔 것까지: 손끝 쪽과 손바닥 쪽(m). 두 사람의 손은 손가락이 굽은 채라 그 오목한 데에 쥘 것을 둔다.
const GRIP: [f32; 2] = [0.082, 0.036];

/// 볕뉘가 새로 맨 부목. `i`번째 사람의 왼손에 붙고, `model`은 몸을 세운 행렬이다.
pub fn splint(out: &mut Vec<Instance>, bones: &mut Vec<Mat4>, kid: &Skeleton, look: &Look, model: Mat4) {
    bones.push(Mat4::IDENTITY);
    out.push(Instance { model: model * kid.wrist(&look.bones, "L"), color: Vec3::ONE.extend(1.0), material: PLAIN, bones: bones.len() as u32, form: DRY, shape: Shape::Splint as u32 });
}

/// 볕뉘의 오른손에서 버팀의 손목으로 감기는 무명 한 가닥.
pub fn linen(out: &mut Vec<Instance>, from: Vec3, to: Vec3) {
    let way = to - from;
    out.push(Instance { form: DRY, ..instance(Shape::Linen, from, Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)), Vec3::new(1.9, way.length(), 1.9), Vec4::ONE, PLAIN) });
}

#[derive(Default)]
pub struct Duo {
    last: Option<Deed>,
    much: f32,
    /// 줄에서 떼는 손이 간 몫.
    loose: f32,
    /// 펴지지 않는 손이 내려와 있는 몫.
    stiff: f32,
}

/// 손등에서 본 엄지 쪽이 `thumb`, 손끝이 `ahead`를 보게 쥔 손. `s`는 오른손이 1, 왼손이 -1이다.
fn fist(s: f32, ahead: Vec3, thumb: Vec3) -> Quat {
    let ahead = ahead.reject_from_normalized(thumb).normalize();
    Quat::from_mat3(&Mat3::from_cols(ahead * s, (-thumb).cross(ahead * s), -thumb))
}

/// 줄을 놓은 손이 굳은 채 머무는 자리(오른쪽, 위, 앞). 칼자루 위, 배 앞이다.
const CLAW: [f32; 3] = [-0.04, 0.89, 0.17];

impl Duo {
    /// 규칙이 한 틱 나아간 뒤, `Animator::tick`의 앞에 부른다. `stiff`는 펴지지 않는 손(1P의 왼손)을 내려 둔 채 걷는 때다.
    pub fn tick(&mut self, a: &mut Animator, p: &Player, deed: Option<Deed>, stiff: bool) {
        let toward = |now: f32, on: bool, ticks: f32| (now + if on { 1.0 } else { -1.0 } / ticks).clamp(0.0, 1.0);
        if self.last.is_some() || self.stiff > 0.0 {
            // 지난 틱에 준 손은 거두고 다시 준다.
            (a.give, a.palms) = ([(Vec3::ZERO, 0.0); 2], None);
        }
        let same = match (deed, self.last) {
            // 줄을 쥔 손은 내리지 않고 그 자리에서 편다.
            (Some(Deed::Open(_)), Some(Deed::Rope(_))) => true,
            (Some(d), Some(l)) => std::mem::discriminant(&d) == std::mem::discriminant(&l),
            _ => true,
        };
        // 다른 일로 바꿀 때는 먼저 쥔 것을 놓는다.
        let reach = if matches!(self.last.or(deed), Some(Deed::Cover(_))) { SNATCH } else { REACH };
        self.much = toward(self.much, deed.is_some() && same, reach);
        if same && deed.is_some() || self.much == 0.0 {
            self.last = deed;
        }
        self.loose = if matches!(self.last, Some(Deed::Open(_))) { toward(self.loose, true, LOOSEN) } else { 0.0 };
        let clenched = stiff;
        self.stiff = toward(self.stiff, stiff, 20.0);
        (a.stoop, a.squat) = (0.0, 0.0);
        let feet = p.pos - Vec3::Y * RADIUS;
        let (way, right) = (p.facing, p.facing.cross(Vec3::Y));
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let (stiff, much) = (ease(self.stiff), ease(self.much));
        // 손은 몸이 보는 쪽이 -z인 좌표에서 돌린다.
        let world = |v: Vec3| right * v.x + Vec3::Y * v.y - way * v.z;
        let place = |side: f32, up: f32, far: f32| feet + world(Vec3::new(side, up, -far));
        let grip = |at: Vec3, s: f32, turn: Quat| at - world(turn * Vec3::new(GRIP[0] * s, -GRIP[1], 0.0));
        // 일곱 해 동안 쥔 그대로 굳은 손. 걸음을 따라 흔들리지 않는다.
        let claw = (place(CLAW[0], CLAW[1], CLAW[2]), fist(-1.0, Vec3::new(0.60, -0.75, -0.10), Vec3::new(0.7, 0.5, -0.5).normalize()));
        let Some(deed) = self.last.filter(|_| much > 0.0) else {
            if stiff > 0.0 {
                (a.give[1], a.palms) = ((claw.0, stiff), Some([Quat::IDENTITY, claw.1]));
            }
            return;
        };
        let idle = (Vec3::ZERO, Quat::IDENTITY);
        // 줄을 쥔 손. 오른손이 위다. 양옆에서 손바닥을 대고 손가락을 줄 너머로 감는다.
        let roped = |at: Vec3, s: f32| {
            let turn = fist(s, Vec3::new(-1.0 * s, 0.15, -0.25), Vec3::Y);
            // 줄은 물레의 손잡이보다 굵다.
            (grip(at.with_y(feet.y + if s > 0.0 { 1.08 } else { 0.94 }), s, turn) - world(turn * Vec3::NEG_Y) * 0.012, turn)
        };
        // 허리와 무릎을 굽힌 각도, 두 손의 자리와 돌린 정도, 오른손의 몫.
        let (stoop, squat, hands, free) = match deed {
            Deed::Crank(at) => {
                let high = at.y - feet.y;
                // 손잡이가 아래나 멀리 가면 허리로 누르고, 위나 가까이 오면 편다.
                let stoop = (0.30 + (0.95 - high) * 1.1 + ((at - feet).dot(way) - 0.36) * 3.2).clamp(0.05, 0.95);
                let hand = |s: f32| {
                    let turn = fist(s, Vec3::new(0.0, -0.35, -1.0), Vec3::X * -s);
                    (grip(at + right * 0.085 * s, s, turn), turn)
                };
                (stoop, 0.0, [hand(1.0), hand(-1.0)], false)
            }
            Deed::Rope(at) => (-0.04, 0.0, [roped(at, 1.0), roped(at, -1.0)], false),
            Deed::Lift(at) => {
                let hand = |s: f32| {
                    let turn = fist(s, Vec3::new(-0.35 * s, 0.45, -1.0), Vec3::new(0.0, 1.0, 0.45).normalize());
                    (grip(at + right * 0.085 * s, s, turn), turn)
                };
                (0.12, 0.0, [hand(1.0), hand(-1.0)], false)
            }
            Deed::Cover(rim) => {
                // 제 허리 뒤의 걸이에서는 걸이 쪽 손 하나로 집고, 앞으로 가져오며 두 손으로 벌려 쥔다. 등 밑으로 내려갈 때는 무릎을 굽힌다.
                let front = ease(((rim - feet).dot(way) / 0.22).clamp(0.0, 1.0));
                let low = ((0.84 - (rim.y - feet.y)) / 0.20).clamp(0.0, 1.0) * front;
                // 모자 챙이 얼굴과 손을 덮지 않게 2P는 허리보다 무릎을 더 굽힌다.
                let (near, back) = if p.special == Special::Glide { (-1.0, 0.6) } else { (1.0, 1.0) };
                let hand = |s: f32| {
                    let held = fist(s, Vec3::new(-0.25 * s, -0.1, -1.0), Vec3::Y);
                    let turn = fist(s, Vec3::new(0.0, -1.0, 0.2), Vec3::NEG_Z).slerp(held, front);
                    let at = grip(rim + right * 0.045 * s, s, turn);
                    if s == near { (at, turn) } else { (place(0.10 * s, 0.84, 0.26).lerp(at, front), held) }
                };
                ((0.12 + 0.34 * front + 0.22 * low) * back, (1.35 - 0.3 * back) * low, [hand(1.0), hand(-1.0)], false)
            }
            Deed::Open(at) => {
                let t = ease(self.loose);
                let hand = |s: f32| {
                    let (from, held) = roped(at, s);
                    let (to, turn) = if s < 0.0 && clenched {
                        (place(-0.15, 1.06, 0.25), held)
                    } else {
                        (place(0.29 * s, 1.00, 0.30), fist(s, Vec3::new(0.35 * s, 0.25, -1.0), Vec3::X * s))
                    };
                    (from.lerp(to, t), held.slerp(turn, t))
                };
                (0.06 * t, 0.0, [hand(1.0), hand(-1.0)], false)
            }
            Deed::Lend(at) => (0.12, 0.0, [idle, (at, fist(-1.0, Vec3::new(0.15, 0.05, -1.0), Vec3::X))], true),
            Deed::Bow => {
                let hand = |s: f32| (place(0.055 * s, 0.70, 0.235), fist(s, Vec3::new(-s, -0.55, -0.25), Vec3::new(0.0, 0.3, -1.0).normalize()));
                (0.62, 0.0, [hand(1.0), hand(-1.0)], false)
            }
        };
        (a.stoop, a.squat) = (stoop * much, squat * much);
        // 굳은 손은 늘어뜨린 팔이 아니라 굳은 자리에서 나가고 그리로 돌아온다.
        let whole = 1.0 - (1.0 - stiff) * (1.0 - much);
        let part = much / whole;
        a.give = [(hands[0].0, if free { 0.0 } else { much }), (claw.0.lerp(hands[1].0, part), whole)];
        a.palms = Some([hands[0].1, claw.1.slerp(hands[1].1, part)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::Cast;
    use crate::shapes::{BIRD, CAT, ONE, TWO};
    use sim::World;
    use sim::castle::Place;
    use sim::level::Level;

    /// 적어 둔 발자리에 서면 두 사람 다 손이 쥘 것에 닿고, 놓으면 지팡이를 쥐던 몸으로 돌아온다.
    #[test]
    fn hands_reach_what_they_hold_and_let_go() {
        let casts = [(ONE, CAT), (TWO, BIRD)].map(|(kid, beast)| Cast::new([kid, beast].map(Skeleton::load)));
        let mut world = World::new(Level::of(Place::Well));
        world.join(0);
        let p = world.players[0].as_mut().unwrap();
        (p.pos, p.prev_pos, p.vel, p.facing, p.ground) = (Vec3::Y * RADIUS, Vec3::Y * RADIUS, Vec3::ZERO, Vec3::NEG_Z, Some(Vec3::Y));
        let p = &*p;
        // 사람은 원점에서 -z를 본다.
        let crank = (0..8).map(|n| (n as f32 * 0.785).sin_cos()).map(|(y, z)| Deed::Crank(Vec3::new(0.0, 0.9 + y * 0.16, -WINCH + z * 0.16)));
        let deeds: Vec<Deed> = crank.chain([Deed::Rope(Vec3::new(0.0, 0.0, -ROPE)), Deed::Lift(Vec3::new(0.0, 1.29, -0.38)), Deed::Open(Vec3::new(0.0, 0.0, -ROPE)), Deed::Cover(Vec3::new(0.0, 0.80, -0.38)), Deed::Lend(Vec3::new(-0.12, 1.13, -0.39)), Deed::Bow]).collect();
        let mut wrong = vec![];
        for (i, cast) in casts.iter().enumerate() {
            for &deed in &deeds {
                let (mut a, mut duo) = (Animator::new(cast), Duo::default());
                a.human = true;
                let mut step = |on: Option<Deed>, ticks: usize| {
                    for _ in 0..ticks {
                        duo.tick(&mut a, p, on, false);
                        a.tick(cast, p, false, false);
                    }
                    let look = a.look(cast, 1.0);
                    let model = Mat4::from_translation(p.pos);
                    (["R", "L"].map(|side| (model * cast.kid.wrist(&look.bones, side)).w_axis.truncate()), a.give.map(|g| g.0), look.palms)
                };
                let (wrists, wanted, busy) = step(Some(deed), 40);
                assert!(busy);
                for n in if matches!(deed, Deed::Lend(_)) { 1..2 } else { 0..2 } {
                    if wrists[n].distance(wanted[n]) > 0.03 {
                        wrong.push(format!("{}P {deed:?} 손 {n}: {} {}", i + 1, wrists[n], wanted[n]));
                    }
                }
                assert!(!step(None, 20).2);
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
