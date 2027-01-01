//! 두 사람이 남탑에서 손으로 하는 일: 물레를 감고, 놓는 줄을 쥐었다 놓고, 짝의 등에 덮개를 씌우고, 고개를 숙인다.
//! 규칙은 무엇을 하는지만 알려 주고(`Deed`), 손이 닿고 떨어지는 것은 여기서 잇는다. 걷는 다리와 숨은 `Animator`의 것 그대로다.

use glam::{Mat3, Mat4, Quat, Vec3, Vec4};
use sim::{Player, RADIUS};

use crate::anim::{Animator, Look, Skeleton};
use crate::models::instance;
use crate::render::{DRY, Instance, PLAIN};
use crate::shapes::Shape;

/// 지금 하는 일. 자리는 모두 세상의 것이다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Deed {
    /// 눕혀 놓은 손잡이를 두 손으로 쥐고 돌린다. 손잡이의 가운데다. 굴대는 사람의 좌우로 눕는다.
    Crank(Vec3),
    /// 늘어진 줄을 두 손으로 쥔다. 줄이 지나는 한 점이고, 높이는 쓰지 않는다.
    Rope(Vec3),
    /// 짝의 등에 덮개를 씌운다. 덮개의 테의 가운데(`Lantern::rim`)다.
    Cover(Vec3),
    /// 말없이 고개를 숙인다.
    Bow,
    /// 굳은 왼손을 볕뉘에게 맡긴다. 그 손목이 놓일 자리다.
    Lend(Vec3),
}

/// 덮개를 씌우러 서는 발자리: 짝의 몸에서 잰 (오른쪽, 뒤)의 거리. 거기서 짝의 등을 보고 선다.
/// 첫째는 2P의 둥근 등을 씌우는 1P, 둘째는 1P의 모난 등을 씌우는 2P다. 등이 저마다 바깥쪽 허리에 있어 바깥에서 옆으로 선다. 뒤에서 보는 화면이 두 손과 등을 다 본다.
pub const BESIDE: [[f32; 2]; 2] = [[0.54, 0.17], [-0.43, 0.28]];

/// 물레의 굴대에서 잰 사람의 발자리. 굴대는 바닥에서 0.9, 손잡이의 팔은 0.16 안이어야 두 손이 한 바퀴를 내내 쥔다.
pub const WINCH: f32 = 0.34;

/// 쥘 줄에서 잰 사람의 발자리.
pub const ROPE: f32 = 0.36;

/// 손이 닿거나 떨어지는 틱.
const REACH: f32 = 10.0;
/// 손목에서 쥔 것까지(m).
const GRIP: f32 = 0.067;

/// 볕뉘가 새로 맨 부목. `i`번째 사람의 왼손에 붙고, `model`은 몸을 세운 행렬이다.
pub fn splint(out: &mut Vec<Instance>, bones: &mut Vec<Mat4>, kid: &Skeleton, look: &Look, model: Mat4) {
    bones.push(Mat4::IDENTITY);
    out.push(Instance { model: model * kid.wrist(&look.bones, "L"), color: Vec3::ONE.extend(1.0), material: PLAIN, bones: bones.len() as u32, form: DRY, shape: Shape::Splint as u32 });
}

/// 볕뉘의 두 손에서 버팀의 손목으로 감기는 무명 한 가닥.
pub fn linen(out: &mut Vec<Instance>, from: Vec3, to: Vec3) {
    let way = to - from;
    out.push(Instance { form: DRY, ..instance(Shape::Linen, from, Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)), Vec3::new(1.0, way.length(), 1.0), Vec4::ONE, PLAIN) });
}

#[derive(Default)]
pub struct Duo {
    last: Option<Deed>,
    much: f32,
    /// 펴지지 않는 손이 내려와 있는 몫.
    stiff: f32,
}

/// 손등에서 본 엄지 쪽이 `thumb`, 손끝이 `ahead`를 보게 쥔 손. `s`는 오른손이 1, 왼손이 -1이다.
fn fist(s: f32, ahead: Vec3, thumb: Vec3) -> Quat {
    let ahead = ahead.reject_from_normalized(thumb).normalize();
    Quat::from_mat3(&Mat3::from_cols(ahead * s, (-thumb).cross(ahead * s), -thumb))
}

impl Duo {
    /// 규칙이 한 틱 나아간 뒤, `Animator::tick`의 앞에 부른다. `stiff`는 펴지지 않는 손(1P의 왼손)을 내려 둔 채 걷는 때다.
    pub fn tick(&mut self, a: &mut Animator, p: &Player, deed: Option<Deed>, stiff: bool) {
        let toward = |now: f32, on: bool, ticks: f32| (now + if on { 1.0 } else { -1.0 } / ticks).clamp(0.0, 1.0);
        if self.last.is_some() || self.stiff > 0.0 {
            // 지난 틱에 준 손은 거두고 다시 준다.
            (a.give, a.palms) = ([(Vec3::ZERO, 0.0); 2], None);
        }
        let same = match (deed, self.last) {
            (Some(d), Some(l)) => std::mem::discriminant(&d) == std::mem::discriminant(&l),
            _ => true,
        };
        // 다른 일로 바꿀 때는 먼저 쥔 것을 놓는다.
        self.much = toward(self.much, deed.is_some() && same, REACH);
        if same && deed.is_some() || self.much == 0.0 {
            self.last = deed;
        }
        self.stiff = toward(self.stiff, stiff, 20.0);
        a.stoop = 0.0;
        let feet = p.pos - Vec3::Y * RADIUS;
        let (way, right) = (p.facing, p.facing.cross(Vec3::Y));
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let (stiff, much) = (ease(self.stiff), ease(self.much));
        // 몸이 보는 쪽이 -z인 좌표에서 손을 돌린다.
        let place = |side: f32, up: f32, far: f32| feet + right * side + Vec3::Y * up + way * far;
        if stiff > 0.0 {
            // 줄을 놓은 손은 일곱 해 동안 쥔 그대로 굳어 있다. 걸음을 따라 흔들리지 않는다.
            (a.give[1], a.palms) = ((place(-0.23, 0.80, 0.14), stiff), Some([Quat::IDENTITY, fist(-1.0, Vec3::new(0.35, -0.75, -0.55), Vec3::new(0.15, 0.35, -0.9).normalize())]));
        }
        let Some(deed) = self.last.filter(|_| much > 0.0) else { return };
        let (stoop, hands) = match deed {
            Deed::Crank(at) => {
                let high = at.y - feet.y;
                // 손잡이가 아래나 멀리 가면 허리로 누르고, 위나 가까이 오면 편다.
                let stoop = (0.30 + (0.95 - high) * 1.1 + ((at - feet).dot(way) - 0.36) * 3.2).clamp(0.05, 0.95);
                let hand = |s: f32| (at + right * 0.085 * s - way * GRIP, fist(s, Vec3::new(0.0, -0.35, -1.0), Vec3::X * -s));
                (stoop, [hand(1.0), hand(-1.0)])
            }
            Deed::Rope(at) => {
                // 오른손이 위다. 몸무게를 조금 뒤로 싣는다.
                let hand = |s: f32, up: f32| {
                    let ahead = Vec3::new(-0.45 * s, 0.1, -1.0).normalize();
                    (at.with_y(feet.y + up) - (right * ahead.x - way * ahead.z) * GRIP, fist(s, ahead, Vec3::Y))
                };
                (-0.06, [hand(1.0, 1.08), hand(-1.0, 0.92)])
            }
            Deed::Cover(rim) => {
                let hand = |s: f32| (rim + right * 0.066 * s - way * GRIP * 0.8 - Vec3::Y * 0.02, fist(s, Vec3::new(-0.25 * s, 0.1, -1.0), Vec3::Y));
                (0.62, [hand(1.0), hand(-1.0)])
            }
            Deed::Lend(at) => {
                let ahead = Vec3::new(0.15, 0.05, -1.0);
                a.give[1] = (at, much);
                a.palms = Some([Quat::IDENTITY, fist(-1.0, ahead, Vec3::X)]);
                a.stoop = 0.12 * much;
                return;
            }
            Deed::Bow => {
                let hand = |s: f32| (place(0.055 * s, 0.70, 0.235), fist(s, Vec3::new(-s, -0.55, -0.25), Vec3::new(0.0, 0.3, -1.0).normalize()));
                (0.62, [hand(1.0), hand(-1.0)])
            }
        };
        a.stoop = stoop * much;
        a.give = hands.map(|h| (h.0, much));
        a.palms = Some(hands.map(|h| h.1));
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
        let deeds: Vec<Deed> = crank.chain([Deed::Rope(Vec3::new(0.0, 0.0, -ROPE)), Deed::Cover(Vec3::new(0.0, 0.80, -0.38)), Deed::Lend(Vec3::new(-0.12, 1.13, -0.39)), Deed::Bow]).collect();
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
