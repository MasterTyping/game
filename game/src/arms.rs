//! 두 주인공이 드는 무기. 같은 번호의 무기가 1P에게는 검, 2P에게는 지팡이다.

use glam::{Quat, Vec3};
use sim::rpg::{FAN, HOPPER, STAR, WEAPONS};

use crate::forms;
use crate::models::{hex, instance};
use crate::render::{Instance, PLAIN, PRICED};
use crate::shapes::Shape::{self, *};

/// 사람마다, 무기마다 몸과 물들 빛의 차례다.
pub(crate) const KIT: [(Shape, &str); 32] = [
    (Sword0, "Sword0"), (SwordGlow0, "SwordGlow0"), (Sword1, "Sword1"), (SwordGlow1, "SwordGlow1"),
    (Sword2, "Sword2"), (SwordGlow2, "SwordGlow2"), (Sword3, "Sword3"), (SwordGlow3, "SwordGlow3"),
    (Sword4, "Sword4"), (SwordGlow4, "SwordGlow4"), (Sword5, "Sword5"), (SwordGlow5, "SwordGlow5"),
    (Sword6, "Sword6"), (SwordGlow6, "SwordGlow6"), (Sword7, "Sword7"), (SwordGlow7, "SwordGlow7"),
    (Staff0, "Staff0"), (StaffGlow0, "StaffGlow0"), (Staff1, "Staff1"), (StaffGlow1, "StaffGlow1"),
    (Staff2, "Staff2"), (StaffGlow2, "StaffGlow2"), (Staff3, "Staff3"), (StaffGlow3, "StaffGlow3"),
    (Staff4, "Staff4"), (StaffGlow4, "StaffGlow4"), (Staff5, "Staff5"), (StaffGlow5, "StaffGlow5"),
    (Staff6, "Staff6"), (StaffGlow6, "StaffGlow6"), (Staff7, "Staff7"), (StaffGlow7, "StaffGlow7"),
];

/// 무기 하나. 쥐는 자리는 (0, -0.3, 0)이고 끝은 +Y, 검의 날은 +Z를 본다. 1은 캐릭터의 0.35다.
pub(crate) fn arm(out: &mut Vec<Instance>, at: Vec3, rot: Quat, who: usize, weapon: usize) {
    put(out, at, rot, 1.0, who, weapon);
}

/// `pair`의 크기.
pub(crate) const PAIR: f32 = 0.66;
/// 좌판과 바닥에서 함께 얻는 검과 지팡이. 앞(+Z)에서 보아 가운데에서 엇갈린다.
pub(crate) fn pair(out: &mut Vec<Instance>, at: Vec3, rot: Quat, weapon: usize) {
    for (who, side, middle) in [(0, 1.0, 0.5), (1, -1.0, -0.63)] {
        // 검은 넓은 옆면을 앞으로 돌리고, 둘이 서로 파고들지 않게 앞뒤로 비킨다.
        let turn = rot * Quat::from_rotation_z(-side * 0.42) * if who == 0 { Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
        put(out, at + rot * Vec3::Z * side * 0.06 - turn * Vec3::Y * middle * PAIR, turn, PAIR, who, weapon);
    }
}

fn put(out: &mut Vec<Instance>, at: Vec3, rot: Quat, size: f32, who: usize, weapon: usize) {
    let glow = match (weapon, WEAPONS[weapon].bubble.element) {
        (_, element @ Some(_)) => forms::color(element),
        (FAN, _) => 0xff8a3d,
        (HOPPER, _) => 0x2fc46b,
        (STAR, _) => 0xffd23d,
        _ => [0xffc46b, 0x7fe6ff][who],
    };
    let first = who * 16 + weapon * 2;
    for (&(shape, _), color) in KIT[first..first + 2].iter().zip([Vec3::ONE, hex(glow)]) {
        // 손에 들거나 상에 놓은 것이라, 눈앞에 와도 값표처럼 비우지 않는다.
        out.push(Instance { form: PRICED, ..instance(shape, at, rot, Vec3::splat(size), color.extend(1.0), PLAIN) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 지팡이는 `anim`의 자세가 땅에 짚는 길이다. 짧으면 떠 보이고 길면 땅에 박힌다.
    #[test]
    fn every_staff_reaches_the_ground() {
        let file = gltf::Gltf::from_slice(include_bytes!("../assets/arms.glb")).unwrap();
        for n in 0..WEAPONS.len() {
            let name = format!("Staff{n}");
            let mesh = file.meshes().find(|m| m.name() == Some(&name)).expect("지팡이가 없다");
            let low = mesh.primitives().map(|p| p.bounding_box().min[1]).fold(f32::MAX, f32::min);
            assert!((low - crate::anim::FOOT.y).abs() < 0.02, "{name}: 발이 {low}에 있다");
        }
    }
}
