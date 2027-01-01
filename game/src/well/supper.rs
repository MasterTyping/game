//! 밥상의 밤에 손이 하는 일: 장여가 솥에서 떠서 두 그릇에 붓고, 두 사람이 처음으로 먹고, 서기가 어머니의 등을 덮는다. 때와 사람의 자리는 `sim::keep::supper`가 정한다.

use glam::{Quat, Vec3};
use sim::World;
use sim::camera::smooth;
use sim::castle::Place;
use sim::folk::{Pose as Act, Who};
use sim::keep::supper::{MOTHER, seat};
use sim::well::POT;

use crate::folk::Folk;
use crate::fx;
use crate::models::{hex, random};
use crate::render::Instance;
use crate::roof::{FLAME, put};
use crate::shapes::Shape::*;

use super::bowls;

/// 그 집의 문 앞에 세운 낮은 등의 크기.
pub const SMALL: f32 = 0.45;

/// 사람이 물건에 맞춰 놓는 두 손목(오른쪽, 왼쪽)과 그 몫, 허리를 굽힌 정도.
#[derive(Default)]
pub struct Hold {
    pub hands: [Option<(Vec3, f32)>; 2],
    pub lean: f32,
}

fn ramp(t: f32, from: f32, to: f32) -> f32 {
    smooth(((t - from) / (to - from)).clamp(0.0, 1.0))
}

/// 틱마다의 자리를 부드럽게 잇는다.
fn path(keys: &[(f32, Vec3)], t: f32) -> Vec3 {
    let n = keys.partition_point(|k| k.0 <= t).clamp(1, keys.len() - 1);
    keys[n - 1].1.lerp(keys[n].1, ramp(t, keys[n - 1].0, keys[n].0))
}

pub fn hold(world: &World, who: Who, feet: Vec3, yaw: f32) -> Option<Hold> {
    match who {
        // 상에 앉은 장여는 두 손을 무릎에 얹는다.
        Who::Jangyeo if world.serving().is_none() => {
            let knee = |s: f32| (feet + Quat::from_rotation_y(yaw) * Vec3::new(0.11 * s, 0.60, -0.25), 1.0);
            world.folk.iter().any(|s| s.who == who && s.pose == Act::Sit).then(|| Hold { hands: [Some(knee(1.0)), Some(knee(-1.0))], lean: 0.2 })
        }
        Who::Jangyeo => {
            let t = world.serving()? as f32;
            let head = ladle(t, feet, yaw);
            let way = Quat::from_rotation_y(yaw);
            let lean = 1.0 - 0.8 * ramp(t, 44.0, 60.0) + 0.8 * ramp(t, 98.0, 112.0) - ramp(t, 188.0, 205.0);
            let shoulder = feet + way * Vec3::new(0.10, 1.11 - 0.05 * lean, -0.02 - 0.15 * lean);
            // 어깨와 국자의 머리 사이에서 자루가 손보다 아래로 처지게 잡는다.
            let to = head - shoulder;
            let far = to.length().clamp(0.28, ARM + LONG - 0.01);
            let along = ((ARM * ARM + far * far - LONG * LONG) / (2.0 * far)).clamp(-ARM, ARM);
            let up = Vec3::Y.reject_from_normalized(to.normalize()).normalize_or(Vec3::Y);
            let hand = shoulder + to.normalize() * along + up * (ARM * ARM - along * along).max(0.0).sqrt();
            Some(Hold { hands: [Some((hand, 1.0)), None], lean })
        }
        Who::Seogi => {
            let t = world.covering()? as f32;
            let (at, rot, [ahead, side]) = cloth(t, feet);
            let much = 1.0 - ramp(t, 116.0, 146.0);
            let grip = |s: f32| (at + rot * (side * 0.125 * s - ahead * 0.05 - Vec3::Y * 0.08), much);
            Some(Hold { hands: [Some(grip(1.0)), Some(grip(-1.0))], lean: 0.5 * ramp(t, 40.0, 75.0) * much })
        }
        _ => None,
    }
}

/// 장여의 팔과 국자의 길이.
const ARM: f32 = 0.33;
const LONG: f32 = 0.56;
/// 버팀의 그릇과 매듭의 그릇에 붓는 처음과 끝의 틱.
const POURS: [[f32; 2]; 2] = [[112.0, 140.0], [158.0, 186.0]];

/// 국자의 머리가 있는 자리. 나르는 동안에는 몸을 따라 돈다.
fn ladle(t: f32, feet: Vec3, yaw: f32) -> Vec3 {
    let broth = POT + Vec3::new(0.10, 0.74, 0.05);
    let over = |n: usize| bowls()[n] + Vec3::new(-0.05, 0.26, 0.0);
    let keys = [(0.0, broth + Vec3::new(0.06, 0.30, 0.0)), (16.0, broth), (34.0, broth + Vec3::new(-0.10, -0.02, -0.06)), (52.0, broth + Vec3::new(0.06, 0.36, 0.0)), (100.0, over(1) - Vec3::X * 0.30), (110.0, over(1)), (142.0, over(1)), (157.0, over(0)), (188.0, over(0)), (210.0, over(0) + Vec3::new(-0.45, 0.10, 0.20))];
    let carried = ramp(t, 50.0, 62.0) * (1.0 - ramp(t, 98.0, 110.0));
    path(&keys, t).lerp(feet + Quat::from_rotation_y(yaw) * Vec3::new(0.12, 1.06, -0.72), carried)
}

/// 어머니의 등에 씌우는 덮개의 가운데와 기울기, 서기가 보는 쪽과 그 오른쪽. 두 손이 밑단의 양옆을 쥐고 등 너머로 올려 끌어내린다.
fn cloth(t: f32, feet: Vec3) -> (Vec3, Quat, [Vec3; 2]) {
    let ahead = (MOTHER - feet).with_y(0.0).normalize();
    let side = ahead.cross(Vec3::Y);
    let rim = MOTHER + FLAME * SMALL;
    let near = |far: f32, high: f32| feet + ahead * far + Vec3::Y * high;
    let at = path(&[(0.0, near(0.25, 0.88)), (36.0, near(0.25, 0.88)), (62.0, near(0.25, 1.20)), (84.0, rim + Vec3::Y * 0.30), (92.0, rim + Vec3::Y * 0.30), (116.0, rim)], t);
    (at, Quat::from_axis_angle(side, 0.55 * ramp(t, 36.0, 62.0) * (1.0 - ramp(t, 74.0, 92.0))), [ahead, side])
}

/// 그 덮개가 내려와 불빛을 가린 몫.
pub fn hid(t: f32) -> f32 {
    ramp(t, 92.0, 116.0)
}

/// 서기가 씌우고 있거나 이미 씌운 덮개의 자리와 기울기.
pub fn shroud(world: &World) -> Option<(Vec3, Quat)> {
    let Some(t) = world.covering() else { return world.hooded().then_some((MOTHER + FLAME * SMALL, Quat::IDENTITY)) };
    let feet = world.folk.iter().find(|s| s.who == Who::Seogi)?.feet;
    let (at, rot, _) = cloth(t as f32, feet);
    Some((at, rot))
}

/// `i`번째 사람의 숟가락이 그릇에서 한 술 떠 입에 갔다가 돌아오는 길의, 그릇에서 잰 머리의 자리. `t`는 90틱이다.
fn bite(i: usize, t: f32) -> Vec3 {
    let (at, way) = seat(i);
    let bowl = bowls()[1 - i];
    let mouth = at + way * MOUTH[i][0] + Vec3::Y * MOUTH[i][1] - bowl;
    path(&[(0.0, REST_IN), (14.0, Vec3::Y * 0.10), (28.0, Vec3::Y * 0.18), (46.0, mouth), (60.0, mouth), (76.0, Vec3::Y * 0.17), (90.0, REST_IN)], t)
}

const REST_IN: Vec3 = Vec3::new(0.0, 0.085, 0.0);
/// 숟가락을 든 사람의 입이 걸상에서 앞으로 나온 거리와 높이.
const MOUTH: [[f32; 2]; 2] = [[0.30, 0.94], [0.37, 0.91]];

/// 손이 그릇에 닿은 뒤 숟가락을 집고, 그릇으로 옮겨, 첫 술을 뜨는 틱.
const PICK: f32 = 24.0;
const DIP: f32 = 46.0;

/// 오른손이 그릇을 놓고 숟가락을 쥔 몫. 한 술 뜨고 나면 숟가락을 그릇에 걸쳐 두고 두 손으로 그릇을 감싼다.
fn held(world: &World, i: usize) -> f32 {
    let t = match world.hushing() {
        Some(h) => h as f32 - 8.0 * i as f32,
        None => world.eating(i).unwrap_or(0) as f32 - DIP,
    };
    let first = if world.hushing().is_some() { ramp(t, 0.0, 10.0) } else { 1.0 };
    first * (1.0 - ramp(t, 78.0, 92.0))
}

/// 숟가락의 머리에서 자루 끝으로 가는 쪽과, 머리의 자리.
fn spoon(world: &World, i: usize) -> (Vec3, Vec3) {
    let (_, way) = seat(i);
    let (bowl, right) = (bowls()[1 - i], way.cross(Vec3::Y));
    let t = world.eating(i).unwrap_or(0) as f32;
    let (lying, held) = (-way, (right * 0.66 - way * 0.50 + Vec3::Y * 0.56).normalize());
    let up = ramp(t, PICK, PICK + 14.0);
    let head = match world.hushing() {
        Some(h) => bowl + bite(i, (h as f32 - 8.0 * i as f32).clamp(0.0, 90.0)),
        None if t < DIP => path(&[(PICK, bowl + right * 0.24 + way * 0.08 + Vec3::Y * 0.02), (PICK + 12.0, bowl + right * 0.10 + Vec3::Y * 0.18), (DIP, bowl + REST_IN)], t),
        None => bowl + bite(i, t - DIP),
    };
    // 입에 가까울수록 자루를 눕힌다.
    let raised = ((head - bowl).dot(-way) / 0.2).clamp(0.0, 1.0) * ramp(t, DIP, DIP + 1.0);
    (lying.lerp(held, up).lerp(right * 0.95 + way * 0.10 - Vec3::Y * 0.05, raised).normalize(), head)
}
const SPOON: f32 = 0.20;

/// 그릇을 감싼 왼손과 숟가락을 든 오른손의 자리와 몫, 손바닥을 돌린 정도. 보는 쪽이 -z인 몸의 좌표로 돌린다.
pub fn hands(world: &World, i: usize) -> Option<([(Vec3, f32); 2], [Quat; 2])> {
    let t = world.eating(i)? as f32;
    let (_, way) = seat(i);
    let (bowl, right) = (bowls()[1 - i], way.cross(Vec3::Y));
    // 손끝이 가는 쪽으로 손을 돌리고, 그 둘레로 손바닥을 세운다.
    let palm = |s: f32, yaw: f32, roll: f32| {
        let along = Quat::from_rotation_y(yaw * s) * Vec3::X * s;
        (Quat::from_axis_angle(along, roll * s) * Quat::from_rotation_y(yaw * s), right * along.x - way * along.z)
    };
    let ((cup, inward), (pinch, across), (wrap, along)) = (palm(-1.0, 1.72, 1.62), palm(1.0, 2.05, 1.2), palm(1.0, 1.72, 1.62));
    let (stem, head) = spoon(world, i);
    let grip = head + stem * (SPOON - 0.03);
    let around = |s: f32, fingers: Vec3| bowl + right * 0.185 * s - fingers * 0.07 + Vec3::Y * 0.085;
    let busy = held(world, i);
    Some(([(around(1.0, along).lerp(grip - across * 0.055, busy), ramp(t, 0.0, PICK)), (around(-1.0, inward), ramp(t, 4.0, 30.0))], [wrap.slerp(pinch, busy), cup]))
}

/// 두 그릇에 국이 찬 정도. 밤에는 식어 줄어 있고, 장여가 부으면 찬다. 먹는 만큼 준다.
fn level(world: &World, n: usize) -> f32 {
    let Some((line, _)) = world.supping() else { return 0.3 };
    let poured = world.serving().map_or(f32::from(u8::from(line >= 4)), |t| ramp(t as f32, POURS[1 - n][0], POURS[1 - n][1]));
    let bites = world.eating(1 - n).map_or(0.0, |t| ramp(t as f32, DIP + 14.0, DIP + 20.0)) + f32::from(u8::from(line > 5 && world.hushing().is_none_or(|h| h > 30)));
    0.3 + 0.7 * poured - 0.12 * bites
}

/// 상의 두 그릇. 4층을 이기기 전에는 아무도 손대지 않은 채 늘 따뜻하고, 그 밤에 처음으로 비운다. 5층을 이기면 볕뉘가 다시 가득 떠 놓는다.
pub fn draw(out: &mut Vec<Instance>, world: &World, folk: &Folk, time: f32, t: f32) {
    let eaten = world.party.cleared.contains(&Place::Keep) && !world.party.cleared.contains(&Place::Steeple) || world.night();
    for (n, at) in bowls().into_iter().enumerate().take(2) {
        let turned = super::laid(n);
        if !eaten {
            put(out, WellFull, at, turned, Vec3::splat(1.5));
            steam(out, time, at + Vec3::Y * 0.12, 0.55, n as u32);
            continue;
        }
        if !world.night() {
            put(out, WellBowl, at, turned, Vec3::splat(1.5));
            continue;
        }
        let full = level(world, n);
        put(out, WellDish, at, turned, Vec3::splat(1.5));
        put(out, WellSoup, at - Vec3::Y * 0.062 * (1.0 - full), turned, Vec3::new(0.5 + 0.5 * full, 1.0, 0.5 + 0.5 * full) * 1.5);
        if full > 0.6 {
            steam(out, time, at + Vec3::Y * 0.12, 0.55 * ((full - 0.6) * 4.0).min(1.0), n as u32);
        }
        let (stem, head) = spoon(world, 1 - n);
        put(out, WellSpoon, head + stem * SPOON, facing(-stem), Vec3::ONE);
    }
    if let (Some(_), Some(hand), Some(palm)) = (world.folk.iter().find(|s| s.pose == Act::Ladle), folk.pinch(Who::Byeotnwi, "R", t), folk.pinch(Who::Byeotnwi, "L", t)) {
        // 볕뉘가 상머리에서 푸는 국. 왼손에 그릇이 있고 국자의 머리는 그 위에 있다.
        let bowl = palm + Vec3::Y * 0.03;
        put(out, WellDish, bowl, Quat::IDENTITY, Vec3::splat(1.2));
        put(out, WellSoup, bowl - Vec3::Y * 0.02, Quat::IDENTITY, Vec3::splat(0.9));
        steam(out, time, bowl + Vec3::Y * 0.1, 0.55, 9);
        let head = bowl + Vec3::Y * 0.16;
        put(out, WellLadle, hand, facing((head - hand).normalize()), Vec3::ONE.with_z(head.distance(hand) / LONG));
    }
    if let (Some(k), Some(hand), Some((feet, yaw))) = (world.serving(), folk.pinch(Who::Jangyeo, "R", t), folk.stands(Who::Jangyeo, t)) {
        let k = (k as f32 - 1.0 + t).max(0.0);
        let head = ladle(k, feet, yaw);
        let tip = POURS.map(|[from, to]| ramp(k, from - 4.0, from + 8.0) * (1.0 - ramp(k, to - 6.0, to + 6.0)));
        let way = (head - hand).normalize();
        let rot = facing(way) * Quat::from_rotation_z(0.75 * (tip[0] - tip[1]));
        put(out, WellLadle, hand, rot, Vec3::ONE.with_z(head.distance(hand) / LONG));
        let left = ramp(k, 22.0, 34.0) - 0.5 * (ramp(k, POURS[0][0], POURS[0][1]) + ramp(k, POURS[1][0], POURS[1][1]));
        if left > 0.05 {
            put(out, WellSoup, head + rot * Vec3::Y * (-0.045 - 0.02 * (1.0 - left)), rot, Vec3::splat(0.50 * (0.6 + 0.4 * left)));
            steam(out, time, head, 0.35, 5);
        }
        for (n, much) in [(1, tip[0]), (0, tip[1])] {
            // 기운 국자의 가장자리에서 그릇까지 흐르는 국 줄기.
            let (from, to) = (head + rot * Vec3::new(if n == 1 { -0.055 } else { 0.055 }, 0.0, 0.0), bowls()[n] + Vec3::Y * (0.06 + 0.06 * level(world, n)));
            for s in (0..30).filter(|_| much > 0.5) {
                let p = from.lerp(to, ((s as f32 + time * 9.0).fract() + s as f32) / 30.0);
                put(out, WellSoup, p - Vec3::Y * 0.02, Quat::from_rotation_y(s as f32), Vec3::new(0.11, 0.9, 0.11));
            }
        }
    }
}

/// -z가 `way`를, y가 되도록 위를 보게 돌린다.
fn facing(way: Vec3) -> Quat {
    let x = way.cross(Vec3::Y).normalize_or(Vec3::X);
    Quat::from_mat3(&glam::Mat3::from_cols(x, x.cross(way), -way))
}

pub fn steam(out: &mut Vec<Instance>, time: f32, at: Vec3, size: f32, seed: u32) {
    for k in 0..5u32 {
        let life = (time * 0.32 + k as f32 / 5.0 + random(seed)).fract();
        let sway = Vec3::new((time * 0.9 + k as f32 * 2.0).sin(), 0.0, (time * 0.7 + k as f32 * 3.0).cos()) * 0.10 * life * size;
        fx::sprite(out, at + Vec3::Y * life * 1.1 * size + sway, (0.22 + 0.5 * life) * size, (hex(0xd8d4cc), 0.20 * (life * std::f32::consts::PI).sin()), (0, 0.0, 0.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 국자와 숟가락과 덮개는 그것을 쥔 팔이 닿는 데에만 있고, 먹는 동작은 그 침묵 안에 끝난다.
    #[test]
    fn nothing_moves_out_of_reach() {
        for t in 0..150 {
            let feet = MOTHER + sim::keep::supper::BESIDE;
            let (at, rot, [ahead, side]) = cloth(t as f32, feet);
            let hand = at + rot * (side * 0.125 - ahead * 0.05 - Vec3::Y * 0.08);
// 굽힌 만큼 어깨도 앞으로 나온다.
            let lean = 0.5 * ramp(t as f32, 40.0, 75.0) * (1.0 - ramp(t as f32, 116.0, 146.0));
            let shoulder = feet + side * 0.13 + ahead * 0.15 * lean + Vec3::Y * (1.17 - 0.05 * lean);
            assert!(t > 116 || hand.distance(shoulder) < 0.44, "{t} {}", hand.distance(shoulder));
        }
        assert!(bite(0, 0.0).distance(bite(0, 90.0)) < 1e-4 && (0..90).all(|t| bite(1, t as f32).y > 0.05));
    }
}
