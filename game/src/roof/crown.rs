//! 너새의 탑의 꼭대기. 다섯째 방에서 올려다보는 탑과 여섯째 방에서 딛고 서는 탑이 한 건물로 보이게 두 방에 같은 것을 그린다.
//!
//! 두 방을 한 화면에서 보는 일은 없다. 그래서 규칙의 자리는 그대로 두고, 다섯째 방의 것을 `SCALE`배로 키워 무대의 밑에 놓는다. 돌리지 않으므로 해와 먼 성이 같은 쪽에 있다.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec3};
use sim::World;
use sim::arena::Piece;
use sim::garden::hill::{CORE, DECKS, DRAFT, RIM, toward};
use sim::roof::ridge::{AXIS, PORCH};

use super::ridge;
use crate::garden::{hill, nest};
use crate::models::instance;
use crate::render::{Instance, PLAIN};
use crate::shapes::Shape::{self, *};

/// 무대의 탑이 다섯째 방의 탑보다 큰 만큼.
pub const SCALE: f32 = CORE / PORCH[1];
/// 다섯째 방의 탑에서 지붕의 바닥이 있는 자리.
const TOP: Vec3 = Vec3::new(AXIS.x, AXIS.y + PORCH[3] + 20.0, AXIS.z);
/// 바깥 지붕의 한 변. 열여섯 모다.
const SIDES: usize = 16;
/// 가운데에서 본 각의 코사인이 이보다 작은 변에 층계의 머리가 섰다.
const WEST: f32 = -0.999;

fn part(out: &mut Vec<Instance>, shape: Shape, at: Mat4) {
    out.push(Instance { model: at, ..instance(shape, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, glam::Vec4::ONE, PLAIN) });
}

/// 벽에서 내쌓은 굴뚝과 부벽. 바깥 지붕이 떨어져도 남는다. `at`은 무대의 가운데다.
fn stays(out: &mut Vec<Instance>, at: Mat4) {
    for turn in DECKS {
        part(out, RidgePier, at * Mat4::from_rotation_y(turn) * Mat4::from_scale(Vec3::splat(SCALE)));
        part(out, RidgeFlue, at * Mat4::from_rotation_y(turn + DRAFT) * Mat4::from_scale(Vec3::splat(SCALE)));
    }
}

/// 바깥 지붕의 한 변에 선 난간돌. 서쪽 끝은 층계의 문이라 비운다.
fn kerbs(out: &mut Vec<Instance>, side: Mat4, turn: f32) {
    let step = 2.0 * RIM * (PI / SIDES as f32).tan() / 5.0;
    for i in 0..5 {
        let z = (i as f32 - 2.0) * step;
        let at = Quat::from_rotation_y(turn) * Vec3::new(RIM, 0.0, z);
        if at.x > 0.0 || at.z.abs() > 2.4 {
            // 같은 돌이 되풀이되어 보이지 않게 하나 걸러 뒤집는다.
            let flip = if i % 2 == 0 { 0.0 } else { PI };
            part(out, RidgeKerb, side * Mat4::from_translation(Vec3::new(RIM + 0.2, 0.0, z)) * Mat4::from_rotation_y(flip) * Mat4::from_scale(Vec3::new(SCALE, SCALE, step / 1.3)));
        }
    }
}

/// 다섯째 방의 탑 위에 올린 무대의 겉모습.
pub fn on_keep(out: &mut Vec<Instance>) {
    let first = out.len();
    nest::shell(out, Vec3::ZERO);
    stays(out, Mat4::IDENTITY);
    for n in 0..SIDES {
        let turn = n as f32 * TAU / SIDES as f32;
        kerbs(out, Mat4::from_rotation_y(turn), turn);
        if n % 2 == 0 {
            part(out, RidgeEave, Mat4::from_rotation_y(turn + PI / SIDES as f32) * Mat4::from_scale(Vec3::splat(SCALE)));
        }
    }
    part(out, RidgeStair, Mat4::from_rotation_y(PI) * Mat4::from_scale(Vec3::splat(SCALE)));
    let small = Mat4::from_translation(TOP) * Mat4::from_scale(Vec3::splat(1.0 / SCALE));
    out[first..].iter_mut().for_each(|i| i.model = small * i.model);
}

/// 무대의 밑: 올라온 탑의 몸과, 달려온 용마루와 골짜기.
pub fn under(out: &mut Vec<Instance>, center: Vec3) {
    stays(out, Mat4::from_translation(center));
    let first = out.len();
    ridge::road(out);
    ridge::surround(out);
    let large = Mat4::from_translation(center) * Mat4::from_scale(Vec3::splat(SCALE)) * Mat4::from_translation(-TOP);
    let mut seen = 0;
    // 백 미터 아래라 길에 놓인 것은 보이지 않고, 나무는 절반이면 된다.
    let far = |i: &Instance| (RidgeHeapA as u32..=RidgeStand as u32).contains(&i.shape) || (VilTree as u32..VilRidge0 as u32).contains(&i.shape) && (i.model.w_axis.x * 7.0) as i32 % 2 == 0;
    out.retain(|i| {
        seen += 1;
        seen <= first || !far(i)
    });
    out[first..].iter_mut().for_each(|i| i.model = large * i.model);
}

/// 층계의 머리가 얹힌 서쪽 조각이 내려앉은 만큼. 다 떨어졌으면 없다.
pub fn west(world: &World) -> Option<f32> {
    let pieces = world.level.floor.iter().flat_map(|f| f.stage.pieces.iter().map(move |p| (f, p)));
    let (_, piece) = pieces.filter(|(_, p)| p.phases.start == 0).find(|(f, p)| p.boxes(&world.level).any(|b| toward(b.center - f.stage.center.unwrap_or_default()).cos() < WEST))?;
    (piece.part < 1.0).then_some(piece.place().1.y)
}

/// 떨어지는 바깥 지붕의 밑짜임과 난간. 서쪽 조각에는 층계의 머리가 얹혀 함께 떨어진다.
pub fn eaves(out: &mut Vec<Instance>, world: &World, center: Vec3, time: f32) {
    let pieces = world.level.floor.iter().flat_map(|f| &f.stage.pieces).filter(|p| p.phases.start == 0);
    for (n, piece) in pieces.enumerate().filter(|(_, p): &(usize, &Piece)| p.part < 1.0) {
        let boxes: Vec<_> = piece.boxes(&world.level).collect();
        let Some(low) = boxes.first().map(|b| b.center.y + b.half.y - center.y) else { continue };
        let tilt = Mat4::from_rotation_z(piece.part * 0.5);
        let base = Mat4::from_translation(center + Vec3::Y * low + hill::shaken(piece, n, time));
        // `ring`의 상자와 같은 데를 축으로 기운다.
        let hung = |turn: f32, far: f32| base * Mat4::from_rotation_y(turn) * Mat4::from_translation(Vec3::X * far) * tilt * Mat4::from_translation(Vec3::NEG_X * far);
        let turns: Vec<f32> = boxes.iter().map(|b| toward(b.center - center)).collect();
        let far = (CORE + RIM) / 2.0;
        turns.iter().for_each(|&turn| kerbs(out, hung(turn, far), turn));
        let middle = toward(boxes.iter().map(|b| (b.center - center).with_y(0.0)).sum());
        let large = Mat4::from_scale(Vec3::splat(SCALE));
        part(out, RidgeEave, hung(middle, far) * large);
        if turns.iter().any(|t| t.cos() < WEST) {
            part(out, RidgeStair, hung(middle, far) * Mat4::from_rotation_y(PI - middle) * large);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::castle::Place;
    use sim::level::Level;

    /// 바깥 지붕이 떨어지면 그 밑짜임과 층계와 등롱도 남지 않는다.
    #[test]
    fn everything_on_the_outer_roof_falls_with_it() {
        let mut w = World::new(Level::of(Place::Roof));
        w.join(0);
        w.face_boss(0);
        let count = |w: &World| {
            let mut out = vec![];
            eaves(&mut out, w, w.level.floor.as_ref().unwrap().stage.center.unwrap(), 0.0);
            [RidgeEave, RidgeStair].map(|s| out.iter().filter(|i| i.shape == s as u32).count())
        };
        assert_eq!((count(&w), west(&w)), ([8, 1], Some(0.0)));
        for piece in w.level.floor.as_mut().unwrap().stage.pieces.iter_mut().filter(|p| p.phases.start == 0) {
            piece.part = 1.0;
        }
        assert_eq!((count(&w), west(&w)), ([0, 0], None));
    }
}
