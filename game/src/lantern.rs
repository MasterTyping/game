//! 두 사람이 허리에 찬 등(`assets/scans/lamps.py`). 규칙에는 없고, 몸이 움직이는 대로 진자처럼 흔들리며 둘레를 비춘다.

use glam::{Mat3, Mat4, Quat, Vec3};
use sim::DT;
use sim::castle::Place;

use crate::anim::Skeleton;
use crate::hall::Lamp;
use crate::models::hex;
use crate::render::{DRY, GLOW, Instance, PLAIN};
use crate::shapes::Shape;

/// 등을 차는 곳.
pub fn worn(place: Place) -> bool {
    place == Place::Roof
}

/// 엉덩이 관절에서 잰 매단 자리. 외투 바깥의 허리띠에서 1P는 칼집이 없는 오른쪽, 2P는 지팡이가 없는 왼쪽이다. +z가 뒤다.
pub const HIP: [Vec3; 2] = [Vec3::new(0.18, 0.015, 0.10), Vec3::new(-0.175, 0.015, 0.09)];
/// 등 뒤로 늘어진 외투 옆자락의 겉을 엉덩이 관절에서 잰 위와 아래.
const COAT: [[Vec3; 2]; 2] = [
    [Vec3::new(0.145, 0.0, 0.10), Vec3::new(0.290, -0.2, 0.10)],
    [Vec3::new(-0.146, 0.0, 0.07), Vec3::new(-0.244, -0.2, 0.07)],
];
/// 등이 늘어질 수 있는 원뿔. 엉덩이의 아래쪽에서 바깥으로 `LEAN`만큼 기운 축에서 `WIDE`까지라, 다리 쪽으로는 거의 들지 않는다(라디안).
const LEAN: f32 = 0.49;
const WIDE: f32 = 0.58;
/// 진자의 길이(m), 아래로 당기는 힘과 잦아드는 힘, 몸이 빨라지고 느려질 때 뒤처지는 정도.
const LONG: f32 = 0.12;
const STIFF: f32 = 80.0;
const DAMP: f32 = 3.5;
const DRAG: f32 = 0.35;
/// 등의 가운데 줄기가 다리뼈에서 떨어지는 거리. 허벅지의 반지름에 등의 반지름을 더했다(m).
const CLEAR: f32 = 0.12;
/// 옆자락에서 떨어지는 거리. 등의 반지름이다(m).
const THICK: f32 = 0.045;
/// 한 틱에 이보다 멀리 가면 옮겨 간 것이다(m).
const JUMP: f32 = 2.0;
/// 고리에서 불꽃까지.
const FLAME: Vec3 = Vec3::new(0.0, -0.124, 0.0);

#[derive(Default)]
pub struct Lantern {
    /// 매단 자리와 그 빠르기.
    at: Vec3,
    speed: Vec3,
    /// 매단 자리에서 등의 끝까지와 그 빠르기, 지난 틱의 것.
    tip: Vec3,
    swing: Vec3,
    before: Vec3,
}

impl Lantern {
    /// `belt`는 매단 자리의 틀(`Skeleton::belt`)이고 `near`는 등이 닿을 것들이다.
    pub fn tick(&mut self, i: usize, belt: Mat4, near: &Near) {
        let at = belt.w_axis.truncate();
        let moved = at - self.at;
        let far = self.tip == Vec3::ZERO || moved.length() > JUMP;
        self.at = at;
        if far {
            (self.speed, self.swing, self.tip) = (Vec3::ZERO, Vec3::ZERO, clear(i, belt, Vec3::NEG_Y, near) * LONG);
            self.before = self.tip;
            return;
        }
        let speed = moved / DT;
        // 착지의 충격에 등이 튀어 오르지 않게 눌러 둔다.
        let push = ((speed - self.speed) / DT * DRAG).clamp_length_max(14.0);
        self.speed = speed;
        self.before = self.tip;
        self.swing += ((Vec3::NEG_Y * LONG - self.tip) * STIFF - self.swing * DAMP - push) * DT;
        let free = self.tip + self.swing * DT;
        self.tip = clear(i, belt, free, near) * LONG;
        // 몸에 부딪치면 그쪽으로 가던 힘을 잃는다.
        self.swing = (self.tip - self.before) / DT;
    }

    /// 두 틱 사이의 `t`에서 그린다. 변신한 만큼(`change`) 몸이 바뀌는 동안에는 차지 않는다.
    pub fn draw(&self, out: &mut Vec<Instance>, bones: &mut Vec<Mat4>, (i, place): (usize, Place), belt: Mat4, (change, t): (f32, f32)) {
        if !worn(place) || change > 0.0 || self.tip == Vec3::ZERO {
            return;
        }
        let model = hung(i, belt, self.before.lerp(self.tip, t).normalize_or(Vec3::NEG_Y));
        // 뼈에 매단 것은 눈앞을 가려도 비워지지 않는다.
        bones.push(Mat4::IDENTITY);
        let part = |shape, color: Vec3, material, form| Instance { model, color: color.extend(1.0), material, bones: bones.len() as u32, form, shape: shape as u32 };
        let [body, pane] = [[Shape::LampRound, Shape::LampRoundPane], [Shape::LampSquare, Shape::LampSquarePane]][i];
        out.push(part(body, Vec3::ONE, PLAIN, DRY));
        out.push(part(pane, hex(0xffb060) * 1.6, GLOW, 0));
    }
}

/// 등이 닿을 것들. 그쪽 다리의 엉덩이, 무릎, 발목과 외투 옆자락의 위와 아래.
pub struct Near {
    leg: [Vec3; 3],
    coat: [Vec3; 2],
}

/// 몸을 세운 `model`에서 등을 매단 자리의 틀과 그 둘레.
pub fn hold(kid: &Skeleton, i: usize, model: Mat4, bones: &[Mat4]) -> (Mat4, Near) {
    let side = if HIP[i].x > 0.0 { "R" } else { "L" };
    let [top, low] = COAT[i];
    let near = Near {
        leg: ["Thigh", "Shin", "Foot"].map(|n| model.transform_point3(kid.stood(bones, &format!("{n}{side}")))),
        coat: [model * kid.belt(bones, top), model * kid.follow(bones, &format!("Coat{side}1"), low)].map(|m| m.w_axis.truncate()),
    };
    (model * kid.belt(bones, HIP[i]), near)
}

/// 엉덩이의 바깥쪽과 아래쪽.
fn sides(i: usize, belt: Mat4) -> (Vec3, Vec3) {
    (belt.transform_vector3(HIP[i].with_y(0.0)).normalize_or(Vec3::X), belt.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y))
}

/// `way`를 늘어질 수 있는 쪽으로 고친다.
fn held(i: usize, belt: Mat4, way: Vec3) -> Vec3 {
    let (out, down) = sides(i, belt);
    let (axis, way) = (down * LEAN.cos() + out * LEAN.sin(), way.normalize_or(down));
    let (turn, angle) = Quat::from_rotation_arc(axis, way).to_axis_angle();
    if angle <= WIDE { way } else { Quat::from_axis_angle(turn, WIDE) * axis }
}

/// 다리나 옆자락이 밀면 `held`에서 바깥으로 더 밀려난다.
fn clear(i: usize, belt: Mat4, way: Vec3, near: &Near) -> Vec3 {
    let (way, out) = (held(i, belt, way), sides(i, belt).0);
    let push = Quat::from_rotation_arc(way, out);
    let [top, low] = near.coat;
    let face = belt.transform_vector3(Vec3::Z).cross(top - low).normalize_or(out);
    let face = face * face.dot(out).signum();
    let free = |w: &Vec3| {
        let stem = stem(belt, *w);
        stem.iter().all(|p| (p - top).dot(face) > THICK) && near.leg.windows(2).all(|bone| gap(stem, [bone[0], bone[1]]) > CLEAR)
    };
    (0..=20).map(|n| Quat::IDENTITY.slerp(push, n as f32 / 20.0) * way).find(free).unwrap_or(out)
}

/// 늘어진 등의 가운데 줄기.
fn stem(belt: Mat4, way: Vec3) -> [Vec3; 2] {
    [0.09, 0.16].map(|far| belt.w_axis.truncate() + way * far)
}

/// 두 토막 사이의 가장 짧은 거리. 촘촘한 점으로 어림한다.
fn gap(a: [Vec3; 2], b: [Vec3; 2]) -> f32 {
    let at = |s: [Vec3; 2], k: i32| s[0].lerp(s[1], k as f32 / 12.0);
    (0..=12).flat_map(|i| (0..=12).map(move |j| (i, j))).map(|(i, j)| at(a, i).distance(at(b, j))).fold(f32::MAX, f32::min)
}

/// 고리를 허리띠에 걸고 몸을 `way`로 늘어뜨린 등. 덮개는 앞쪽을 비스듬히 가리고, 옆과 뒤로는 빛이 보인다.
fn hung(i: usize, belt: Mat4, way: Vec3) -> Mat4 {
    let y = -way;
    let x = y.cross(sides(i, belt).0).normalize_or(Vec3::X);
    Mat4::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), belt.w_axis.truncate()) * Mat4::from_rotation_y(1.2 * HIP[i].x.signum())
}

/// 그려진 허리등이 내는 빛.
pub fn lights(instances: &[Instance]) -> impl Iterator<Item = Lamp> + '_ {
    [Shape::LampRoundPane, Shape::LampSquarePane].into_iter().enumerate().flat_map(move |(i, shape)| {
        instances.iter().filter(move |p| p.shape == shape as u32).map(move |p| Lamp { at: p.model.transform_point3(FLAME), radius: 4.5, color: hex(0xffb060) * 1.4, seed: i as f32 * 2.3 })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Animator, Cast};
    use crate::shapes::{BIRD, CAT, ONE, TWO};
    use sim::level::Level;
    use sim::World;

    /// 자동 조종으로 다섯 방을 지나고, 벽을 타는 동안에도 등은 다리에 박히지 않는다.
    #[test]
    fn the_lamp_stays_off_the_legs() {
        let casts = [(ONE, CAT), (TWO, BIRD)].map(|(kid, beast)| Cast::new([kid, beast].map(Skeleton::load)));
        let all = crate::shapes::build();
        let skins = [Shape::One, Shape::Two].map(|s| { let r = &all.ranges[s as usize]; &all.vertices[r.start as usize..r.end as usize] });
        let arms = [0, 1].map(|i: usize| ["ArmL", "ForeL", "HandL", "ArmR", "ForeR", "HandR"].map(|n| casts[i].kid.joint(n)));
        let mut seen = std::collections::BTreeMap::new();
        for room in 0..5 {
            let mut world = World::new(Level::of(Place::Roof));
            world.start_in(room);
            (0..2).for_each(|i| world.join(i));
            world.story = false;
            let mut animators: [Animator; 2] = std::array::from_fn(|i| Animator::new(&casts[i]));
            let mut lanterns: [Lantern; 2] = Default::default();
            for tick in 0..2400 {
                world.step(std::array::from_fn(|i| world.bot(i)));
                for i in 0..2 {
                    // 봇은 벽을 타지 않으므로 마지막 1초는 붙어 있는 것으로 친다.
                    if let Some(p) = world.players[i].as_mut().filter(|_| tick >= 2340) {
                        (p.ground, p.grind, p.sliding, p.vel) = (None, None, Some(Vec3::X), Vec3::NEG_Y * 2.0);
                    }
                    let Some(p) = &world.players[i] else { continue };
                    animators[i].human = true;
                    animators[i].tick(&casts[i], p, false, false);
                    let look = animators[i].look(&casts[i], 1.0);
                    let model = crate::models::posture(&world, (i, p), 1.0, &look);
                    let (belt, around) = hold(&casts[i].kid, i, model, &look.bones);
                    lanterns[i].tick(i, belt, &around);
                    if look.change > 0.0 || !p.active() {
                        continue;
                    }
                    let body = stem(belt, lanterns[i].tip / LONG);
                    let near = around.leg.windows(2).map(|b| gap(body, [b[0], b[1]])).fold(f32::MAX, f32::min);
                    let deed = if p.grind.is_some_and(|g| g.on) { "레일" } else if p.sliding.is_some() { "벽" } else if p.ground.is_none() { "공중" } else { "달리기" };
                    let e = seen.entry((i, deed)).or_insert((f32::MAX, 0, 0, 0));
                    e.0 = near.min(e.0);
                    if tick % 5 == 0 {
                        // 옷과 다리의 정점이 등의 몸통 안에 드는지도 본다.
                        let back = hung(i, belt, lanterns[i].tip / LONG).inverse() * model;
                        let inside: std::collections::BTreeSet<_> = skins[i].iter().filter(|v| {
                            let at = (0..4).map(|k| back.transform_point3(look.bones[v.joints[k] as usize].transform_point3(v.position)) * f32::from(v.weights[k]) / 255.0).sum::<Vec3>();
                            (-0.168..-0.045).contains(&at.y) && at.with_y(0.0).length() < 0.034
                        }).map(|v| arms[i].contains(&(v.joints[0] as usize))).collect();
                        e.1 += 1;
                        e.2 += u32::from(inside.contains(&false));
                        e.3 += u32::from(inside.contains(&true));
                    }
                }
            }
        }
        println!("{seen:?}");
        for i in 0..2 {
            for deed in ["레일", "벽", "공중", "달리기"] {
                let (near, all, cloth, arm) = *seen.get(&(i, deed)).unwrap_or_else(|| panic!("{i}: {deed}을 보지 못했다"));
                assert!(near > 0.10, "{i} {deed}: 등이 다리에 {near}까지 다가온다");
                assert_eq!(cloth, 0, "{i} {deed}: 등이 옷에 묻힌다");
                // 흔드는 손이 스치는 것은 봐준다.
                assert!(arm * 25 < all, "{i} {deed}: {all}번 가운데 {arm}번 팔에 묻힌다");
            }
        }
    }
}
