//! 바닥 밑의 갱: 떨어져 엇갈려 낀 색유리 넉 장과, 그 유리를 지나며 물드는 달빛.

use glam::{Mat4, Quat, Vec3};
use sim::castle::Place;
use sim::crystal::floor::{UNDER, at};
use sim::crystal::well::{EAST, PANES, TOP, plane};

use super::THEME;
use crate::dressing::gothic;
use crate::fx;
use crate::models::{hex, instance};
use crate::render::{BRICK, Instance, LUCENT, PLAIN};
use crate::shapes::Shape::*;

/// 유리마다의 빛깔. 내려갈수록 차고 깊어진다. 깨지는 데의 하늘빛과는 다르다.
const HUES: [u32; 4] = [0xe0a048, 0xb85a4a, 0x7a58b8, 0x2f8f78];
/// `mason.py`가 만든 유리의 본래 길이.
const LONG: f32 = 25.0;

pub fn decor(out: &mut Vec<Instance>) {
    for (n, (from, _, [crack, _])) in PANES.into_iter().enumerate() {
        let [a, b] = [from, crack].map(|x| at(UNDER, x, plane(n, x), 0.0));
        let (line, side) = ((b - a) / LONG, Vec3::Z * (b.x - a.x).signum());
        let model = Mat4::from_cols(line.extend(0.0), side.cross(line).normalize().extend(0.0), side.extend(0.0), a.extend(1.0));
        for (shape, color, material, form) in [(WellPane, hex(THEME.trim) * 2.0, BRICK, 0), (WellGlass, hex(HUES[n]) * 1.5, PLAIN, LUCENT)] {
            out.push(Instance { model, form, ..instance(shape, a, Quat::IDENTITY, Vec3::ONE, color.extend(1.0), material) });
        }
    }
    let lamp = hex(gothic::style(Place::Crystal).lamp);
    for (x, y) in [(1.2, TOP), (EAST - 0.9, plane(0, EAST)), (0.9, plane(1, 0.0)), (EAST - 0.9, plane(2, EAST))] {
        gothic::candelabrum(out, at(UNDER, x, y, -4.2), Quat::IDENTITY, lamp);
    }
}

/// 유리마다 그 빛깔로 물든 빛줄기가 다음 유리로 비스듬히 내린다.
pub fn scene(out: &mut Vec<Instance>, time: f32) {
    for (n, (from, _, [crack, _])) in PANES.into_iter().enumerate() {
        for k in 0..4 {
            let x = from + (crack - from) * (k as f32 + 0.6) / 4.6;
            let (top, low) = (plane(n, x) - 0.8, if n < 3 { plane(n + 1, x) } else { 5.5 });
            let breath = 0.8 + 0.2 * (time * 0.6 + k as f32 * 1.9 + n as f32).sin();
            fx::beam(out, at(UNDER, x, top, -1.6), at(UNDER, x + 1.4, low, -0.4), 1.1, fx::Style::Tint(hex(HUES[n])), 0.09 * breath);
        }
    }
}
