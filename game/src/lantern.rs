//! 두 사람이 허리에 찬 등(`assets/scans/lamps.py`). 규칙에는 없고, 허리띠에 박은 쇠걸이 끝에서 몸이 움직이는 대로 흔들리며 둘레를 비춘다.
//! 혼자면 짝의 등까지 함께 차고, 짝이 들어오면 돌려준다. 옛 성의 지하실에서 서로의 등을 바꿔 찬 다음부터는 끝까지 그대로다(`World::swapped`).

use std::collections::HashSet;
use std::sync::OnceLock;

use glam::{Mat3, Mat4, Quat, Vec3};
use sim::{DT, World};

use crate::anim::{Look, Skeleton};
use crate::hall::Lamp;
use crate::models::hex;
use crate::render::{DRY, GLOW, Instance, PLAIN};
use crate::shapes::{ONE, Shape, TWO};

/// 등을 찬 때. 처음 깨어나 집어 들기 전에는 머리맡에 놓여 있다.
pub fn worn(world: &World) -> bool {
    world.place().remade() && world.bedside().is_none()
}

/// 쇠걸이를 박은 허리띠의 자리(엉덩이 관절에서 잰 것, +z가 뒤)와, 걸이가 뒤에서 오른쪽으로 돌아간 각도(라디안).
/// 사람마다 제 등과, 혼자일 때 맡은 짝의 등이다. 1P는 칼집이, 2P는 지팡이가 없는 쪽이고, 옷자락과 팔이 가장 덜 지나는 데를 재어 골랐다.
const PEGS: [[(Vec3, f32); 2]; 2] = [
    [(Vec3::new(0.125, 0.01, 0.075), 0.52), (Vec3::new(-0.03, 0.01, 0.110), -0.15)],
    [(Vec3::new(-0.105, 0.0, 0.095), -0.70), (Vec3::new(0.105, 0.0, 0.095), 0.70)],
];
/// 걸이의 뿌리에서 고리를 거는 데까지. `lamps.py`의 `HOOK`과 같다.
const HOOK: Vec3 = Vec3::new(0.0, 0.0325, 0.110);
/// 진자의 길이(m), 아래로 당기는 힘과 잦아드는 힘, 몸이 빨라지고 느려질 때 뒤처지는 정도와 그 한계.
const LONG: f32 = 0.10;
const STIFF: f32 = 90.0;
const DAMP: f32 = 3.0;
const DRAG: f32 = 0.35;
const PUSH: f32 = 6.0;
/// 1P의 둥근 등과 2P의 모난 등. 몸통과 빛이 드는 뿔이다.
const SHAPES: [[Shape; 2]; 2] = [[Shape::LampRound, Shape::LampRoundPane], [Shape::LampSquare, Shape::LampSquarePane]];
/// 등의 몸통이 고리에서 시작하고 끝나는 데와, 옷에서 떨어지는 반지름(m).
const BODY: [f32; 2] = [0.03, 0.137];
const THICK: f32 = 0.042;
/// 한 틱에 이보다 멀리 가면 옮겨 간 것이다(m).
const JUMP: f32 = 2.0;
/// 고리에서 불꽃까지(m).
const FLAME: f32 = 0.10;

#[derive(Default)]
pub struct Lantern {
    /// 차고 있는 사람. 바뀌면 새로 건다.
    wearer: Option<usize>,
    /// 고리의 자리와 그 빠르기.
    at: Vec3,
    speed: Vec3,
    /// 고리에서 등이 늘어진 쪽과 그 빠르기, 지난 틱의 것.
    tip: Vec3,
    swing: Vec3,
    before: Vec3,
    /// 지난 틱과 이번 틱의 불꽃. 맞은 몸이 깜박여도 둘레를 비추는 빛은 그대로다.
    flames: Option<[Vec3; 2]>,
    /// 손에 들린 자리와 그 몫. 등을 건네는 동안에만 있다.
    pub held: Option<(Vec3, f32)>,
}

/// `k`번째 등을 찬 사람. 짝이 없으면 남은 사람이 맡는다. 등을 바꾼 다음에는 저마다 상대의 것만 찬다. 혼자여도 제 것까지 도로 맡지 않고, 그것은 짝이 찬다.
pub fn wearer(world: &World, k: usize) -> Option<usize> {
    if world.swapped() {
        return Some(1 - k).filter(|&i| world.players[i].is_some() || world.fleshed());
    }
    [k, 1 - k].into_iter().find(|&i| world.players[i].is_some())
}

/// 등을 건네는 동안 `k`번째 등이 들린 자리와 그 몫, 그리고 저마다 오른손과 왼손을 뻗을 자리와 몫. 둘은 마주 서 있어 한 사람의 오른손과 상대의 왼손이 나란하다.
pub fn passing(world: &World) -> Option<([(Vec3, f32); 2], [[(Vec3, f32); 2]; 2])> {
    let (out, cross) = world.passing()?;
    let body = |i: usize| world.players[i].as_ref().map(|p| (p.pos - Vec3::Y * sim::RADIUS, p.facing)).or_else(|| world.shade().map(|s| (s.feet, s.facing)));
    let bodies = [body(0)?, body(1)?];
    let hand = |i: usize, side: f32| {
        let (feet, facing) = bodies[i];
        feet + facing * 0.44 + facing.cross(Vec3::Y) * 0.17 * side + Vec3::Y * 1.02
    };
    let held = [0, 1].map(|k| (hand(k, 1.0).lerp(hand(1 - k, -1.0), cross), out[k]));
    let hands = [0, 1].map(|i| [(hand(i, 1.0), out[i] * (1.0 - cross)), (hand(i, -1.0), out[i] * (cross * 4.0).min(1.0))]);
    Some((held, hands))
}

/// `i`번째 사람의 몸에서 `k`번째 등을 거는 쇠걸이의 틀.
fn peg(kid: &Skeleton, bones: &[Mat4], (i, k): (usize, usize)) -> Mat4 {
    let (at, turn) = PEGS[i][usize::from(i != k)];
    kid.belt(bones, at) * Mat4::from_rotation_y(turn)
}

impl Lantern {
    /// `who`는 찬 사람과 몇 번째 등인지고, `model`은 몸을 세운 행렬이다.
    pub fn tick(&mut self, who: (usize, usize), kid: &Skeleton, model: Mat4, look: &Look) {
        if look.beast {
            // 동물의 뼈대에는 허리띠가 없다.
            *self = Self::default();
            return;
        }
        let arm = model * peg(kid, &look.bones, who);
        let at = arm.transform_point3(HOOK);
        let near = body(who.0, kid).near(model, &look.bones, at);
        let far = self.wearer != Some(who.0) || at.distance(self.at) > JUMP;
        let speed = (at - self.at) / DT;
        self.before = self.tip;
        if far {
            *self = Self { held: self.held, wearer: Some(who.0), at, tip: clear(arm, Vec3::NEG_Y, &near) * LONG, ..Self::default() };
            self.before = self.tip;
        } else {
            // 착지의 충격에 등이 튀어 오르지 않게 눌러 둔다.
            let push = ((speed - self.speed) / DT * DRAG).clamp_length_max(PUSH);
            (self.at, self.speed) = (at, speed);
            self.swing += ((Vec3::NEG_Y * LONG - self.tip) * STIFF - self.swing * DAMP - push) * DT;
            let free = self.tip + self.swing * DT;
            self.tip = clear(arm, free.normalize_or(Vec3::NEG_Y), &near) * LONG;
            // 옷에 닿으면 그쪽으로 가던 힘을 잃고 기댄다.
            let back = (self.tip - free).normalize_or_zero();
            self.swing -= back * self.swing.dot(back).min(0.0);
        }
        let flame = at + self.tip.normalize_or(Vec3::NEG_Y) * FLAME;
        let flame = self.held.map_or(flame, |(hand, much)| flame.lerp(hand + Vec3::NEG_Y * FLAME, much));
        let last = self.flames.filter(|_| !far).map_or(flame, |f| f[1]);
        self.flames = (look.change == 0.0).then_some([last, flame]);
    }

    /// 두 틱 사이의 `t`에서 그린다. 변신한 몸은 차지 않는다.
    pub fn draw(&self, out: &mut Vec<Instance>, bones: &mut Vec<Mat4>, who: (usize, usize), kid: &Skeleton, model: Mat4, (look, t, glow): (&Look, f32, f32)) {
        if self.flames.is_none() || look.change > 0.0 || self.wearer != Some(who.0) {
            return;
        }
        let arm = model * peg(kid, &look.bones, who);
        let mut lamp = hung(arm, self.before.lerp(self.tip, t).normalize_or(Vec3::NEG_Y));
        if let Some((hand, much)) = self.held {
            lamp.w_axis = lamp.w_axis.lerp(hand.extend(1.0), much);
        }
        // 뼈에 매단 것은 눈앞을 가려도 비워지지 않는다.
        bones.push(Mat4::IDENTITY);
        let [body, pane] = SHAPES[who.1];
        for (shape, model, material, form, lit) in [(Shape::LampArm, arm, PLAIN, DRY, 1.0), (body, lamp, PLAIN, DRY, 1.0), (pane, lamp, GLOW, 0, glow)] {
            out.push(Instance { model, color: (Vec3::ONE * lit).extend(1.0), material, bones: bones.len() as u32, form, shape: shape as u32 });
        }
    }
}

/// 등이 기댈 몸과 옷자락의 겉을 성기게 고른 점. 팔은 스쳐 지나가므로 뺀다.
struct Body(Vec<(Vec3, [u8; 4], [f32; 4])>);

fn body(i: usize, kid: &Skeleton) -> &'static Body {
    static BODIES: [OnceLock<Body>; 2] = [const { OnceLock::new() }; 2];
    BODIES[i].get_or_init(|| {
        const GRAIN: f32 = 0.014;
        let still = kid.belt(&kid.upright(), Vec3::ZERO).inverse();
        let limbs: Vec<usize> = ["ArmL", "ForeL", "HandL", "ArmR", "ForeR", "HandR", "Head"].map(|n| kid.joint(n)).into();
        let mut seen = HashSet::new();
        let mut points = crate::shapes::skin([ONE, TWO][i]);
        points.retain(|(p, joints, weights)| {
            let most = (0..4).max_by(|&a, &b| weights[a].total_cmp(&weights[b])).unwrap_or(0);
            let p = still.transform_point3(*p);
            !limbs.contains(&usize::from(joints[most])) && p.length() < 0.62 && seen.insert((p / GRAIN).floor().as_ivec3())
        });
        Body(points)
    })
}

impl Body {
    /// 고리 둘레에 온 점들을 고리에서 잰 자리.
    fn near(&self, model: Mat4, bones: &[Mat4], at: Vec3) -> Vec<Vec3> {
        let bones: Vec<Mat4> = bones.iter().map(|b| model * *b).collect();
        let stood = |(p, joints, weights): &(Vec3, [u8; 4], [f32; 4])| (0..4).map(|k| bones[usize::from(joints[k])].transform_point3(*p) * weights[k]).sum::<Vec3>() - at;
        self.0.iter().map(stood).filter(|p| p.length() < BODY[1] + THICK).collect()
    }
}

/// `way`로 늘어진 등의 가운데 줄기에서 가장 가까운 옷까지의 거리.
fn gap(way: Vec3, near: &[Vec3]) -> f32 {
    near.iter().map(|p| (p - way * p.dot(way), p.dot(way))).filter(|(_, along)| (BODY[0]..BODY[1]).contains(along)).map(|(off, _)| off.length()).fold(f32::MAX, f32::min)
}

/// 늘어진 쪽 `way`가 옷에 묻히면, 바깥의 세 쪽 가운데 가장 덜 밀리는 쪽으로 옷의 겉까지 민다.
/// 뒤집힌 옷자락이 걸이까지 덮었으면 가장 트인 쪽으로 둔다.
fn clear(arm: Mat4, way: Vec3, near: &[Vec3]) -> Vec3 {
    if gap(way, near) > THICK {
        return way;
    }
    let sides = [0.0, 0.9, -0.9].map(|a: f32| way.cross(arm.transform_vector3(Vec3::new(a.sin(), 0.0, a.cos()))).normalize_or(Vec3::X));
    let ways = || (1..=90).flat_map(|n| sides.map(|axis| Quat::from_axis_angle(axis, n as f32 * 0.02) * way));
    ways().find(|w| gap(*w, near) > THICK).unwrap_or_else(|| ways().max_by(|a, b| gap(*a, near).total_cmp(&gap(*b, near))).unwrap_or(way))
}

/// 고리를 걸이 끝에 걸고 몸을 `way`로 늘어뜨린 등. 덮개는 몸 쪽을 가리고 바깥과 뒤로는 빛이 보인다.
fn hung(arm: Mat4, way: Vec3) -> Mat4 {
    let y = -way;
    let x = y.cross(arm.transform_vector3(Vec3::Z)).normalize_or(Vec3::X);
    Mat4::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), arm.transform_point3(HOOK))
}

/// 아직 차지 않아 `foot`의 바닥에 놓인 `k`번째 등.
pub fn laid(out: &mut Vec<Instance>, k: usize, foot: Vec3, turn: f32) {
    let model = Mat4::from_rotation_translation(Quat::from_rotation_y(turn), foot + Vec3::Y * BODY[1]);
    let [body, pane] = SHAPES[k];
    for (shape, material, form) in [(body, PLAIN, DRY), (pane, GLOW, 0)] {
        out.push(Instance { model, color: Vec3::ONE.extend(1.0), material, bones: 0, form, shape: shape as u32 });
    }
}

/// 허리등이 두 틱 사이의 `t`에서 내는 빛.
/// `glow`는 두 등의 밝기다(`World::lamp`).
pub fn lights<'a>(lanterns: &'a [Lantern; 2], t: f32, world: &'a World) -> impl Iterator<Item = Lamp> + 'a {
    lanterns.iter().enumerate().filter_map(move |(k, l)| l.flames.map(|[a, b]| Lamp { at: a.lerp(b, t), radius: 3.6, color: hex(0xffb060) * 0.75 * world.wick(k), seed: k as f32 * 2.3 }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Animator, Cast};
    use crate::shapes::{BIRD, CAT, ONE, TWO};
    use sim::castle::Place;
    use sim::level::Level;
    use sim::World;

    /// 지하실에서 바꾼 등은 저마다 상대의 허리에 있다. 혼자면 제 등은 아무도 차지 않는다.
    #[test]
    fn swapped_lamps_stay_with_the_other() {
        let worn = |players: &[usize], swapped: bool| {
            let mut world = World::new(Level::of(Place::Keep));
            world.story = true;
            world.start_in(sim::keep::CELLAR);
            players.iter().for_each(|&i| world.join(i));
            for tick in 0..60 * 200 {
                if world.room() != Some(sim::keep::CELLAR) || !swapped {
                    break;
                }
                let push = sim::Input { jump: tick % 8 == 0, ..sim::Input::IDLE };
                world.step([0, 1].map(|i| if world.talk.is_some() { push } else { world.bot(i) }));
            }
            assert_eq!(world.swapped(), swapped);
            // 지하실을 나서면 혼자인 사람 곁의 짝도 없다.
            [0, 1].map(|k| wearer(&world, k))
        };
        assert_eq!([worn(&[0, 1], false), worn(&[0], false), worn(&[1], false)], [[Some(0), Some(1)], [Some(0); 2], [Some(1); 2]]);
        assert_eq!([worn(&[0, 1], true), worn(&[0], true), worn(&[1], true)], [[Some(1), Some(0)], [None, Some(0)], [Some(1), None]]);
    }

    /// 자동 조종으로 다섯 방을 지나고, 구르는 동안에도 등은 옷에 묻히지 않고, 서 있을 때는 곧게 늘어진다.
    /// 혼자일 때 맡은 짝의 등도 같다.
    #[test]
    fn the_lamps_hang_down_clear_of_the_clothes() {
        let casts = [(ONE, CAT), (TWO, BIRD)].map(|(kid, beast)| Cast::new([kid, beast].map(Skeleton::load)));
        let mut seen = std::collections::BTreeMap::<(usize, usize, &str), [f32; 4]>::new();
        for (room, alone) in (0..5).flat_map(|room| [None, Some(0), Some(1)].map(|alone| (room, alone))) {
            let mut world = World::new(Level::of(Place::Roof));
            world.start_in(room);
            (0..2).filter(|i| alone.is_none_or(|a| a == *i)).for_each(|i| world.join(i));
            world.story = false;
            let mut animators: [Animator; 2] = std::array::from_fn(|i| Animator::new(&casts[i]));
            let mut lanterns: [Lantern; 2] = Default::default();
            for tick in 0..1500 {
                let mut inputs: [_; 2] = std::array::from_fn(|i| world.bot(i));
                // 봇은 구르지 않으므로 뒤의 절반에는 구르기를 쥐여 준다.
                inputs.iter_mut().for_each(|n| n.roll |= tick > 750 && tick % 180 > 60);
                world.step(inputs);
                for i in 0..2 {
                    // 벽도 타지 않으므로 마지막 1초는 붙어 있는 것으로 친다.
                    if let Some(p) = world.players[i].as_mut().filter(|_| tick >= 1440) {
                        (p.ground, p.grind, p.sliding, p.vel) = (None, None, Some(Vec3::X), Vec3::NEG_Y * 2.0);
                    }
                    let Some(p) = &world.players[i] else { continue };
                    animators[i].human = true;
                    animators[i].tick(&casts[i], p, false, false);
                    let look = animators[i].look(&casts[i], 1.0);
                    let model = crate::models::posture(&world, (i, p), 1.0, &look);
                    for k in (0..2).filter(|&k| wearer(&world, k) == Some(i)) {
                        lanterns[k].tick((i, k), &casts[i].kid, model, &look);
                        if look.change > 0.0 || !p.active() {
                            continue;
                        }
                        let l = &lanterns[k];
                        let way = l.tip.normalize();
                        let deed = if p.grind.is_some_and(|g| g.on) { "레일" } else if p.sliding.is_some() { "벽" } else if p.rolling { "구르기" } else if p.ground.is_none() { "공중" } else if p.vel.with_y(0.0).length() < 0.3 { "서기" } else { "달리기" };
                        let e = seen.entry((i, k, deed)).or_default();
                        let lean = way.angle_between(Vec3::NEG_Y).to_degrees();
                        e[0] += 1.0;
                        e[1] += lean;
                        e[2] = e[2].max(lean);
                        e[3] += f32::from(u8::from(gap(way, &body(i, &casts[i].kid).near(model, &look.bones, l.at)) < THICK * 0.95));
                    }
                }
            }
        }
        for (key, [all, lean, most, sunk]) in &seen {
            println!("{key:?}: {all}틱, 기울기 평균 {:.0}도 최대 {most:.0}도, 묻힘 {:.1}%", lean / all, sunk * 100.0 / all);
        }
        for (key @ (_, _, deed), [all, lean, _, sunk]) in seen {
            // 벽에 붙어 미끄러질 때는 뒤집혀 올라온 옷자락이 걸이까지 덮기도 한다.
            assert!(deed == "벽" || sunk * 100.0 <= all, "{key:?}: 등이 옷에 묻힌다");
            assert!(deed != "서기" || lean / all < 12.0, "{key:?}: 서 있는데 등이 {}도 기운다", lean / all);
        }
    }

    /// 맞아서 몸이 깜박이는 동안에도 불빛은 꺼지지 않고, 혼자면 등 둘을 다 찬다.
    #[test]
    fn the_light_never_blinks_and_one_hero_wears_both() {
        let cast = Cast::new([ONE, CAT].map(Skeleton::load));
        let mut world = World::new(Level::of(Place::Roof));
        world.join(0);
        assert_eq!([0, 1].map(|k| wearer(&world, k)), [Some(0); 2]);
        let animator = Animator::new(&cast);
        let mut lanterns: [Lantern; 2] = Default::default();
        for tick in 0..sim::INVULNERABLE_TICKS {
            let p = world.players[0].as_mut().unwrap();
            p.invulnerable = sim::INVULNERABLE_TICKS - tick;
            let (p, look) = (world.players[0].as_ref().unwrap(), animator.look(&cast, 1.0));
            let model = crate::models::posture(&world, (0, p), 1.0, &look);
            lanterns.iter_mut().enumerate().for_each(|(k, l)| l.tick((0, k), &cast.kid, model, &look));
            assert_eq!(lights(&lanterns, 0.5, &world).count(), 2);
        }
        world.join(1);
        assert_eq!([0, 1].map(|k| wearer(&world, k)), [Some(0), Some(1)]);
    }
}
