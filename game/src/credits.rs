//! 끝 층의 이름. 꼭대기의 빈 밧줄과 마을 위로 올라간다.
//!
//! 만든 이의 이름만 적고 모형의 제목은 적지 않는다. 이름은 `assets/CREDITS.md`의 것이고 시험이 둘을 견준다.

use glam::Vec2;
use sim::summit::CREDITS;
use sim::summit::tale::FADE;
use sim::{DT, World};

use crate::hud::{CREAM, GOLD, gilded, outlined, prompts, rgba};
use crate::ui::{Align, Ui};

const FIRST: &str = "마감돌";
const LAST: &str = "함께 놓아 준 그대에게";

const NAMES: [(&str, &[&str]); 4] = [
    ("바탕이 된 모형 (CC BY)", &["Lars Keller", "Jonas Sandoval", "Otto Romero", "Anika Vidal", "Luca Kimura", "Noor Souza", "Arjun Silva", "Olga Alvarez", "Pigcraft", "LapaModels", "inessato93", "Vladyslav Nazymok"]),
    ("집과 살림", &["karaman", "Daria Borovleva", "Kilutica 3d"]),
    ("몸짓과 돌의 결", &["Quaternius", "Poly Haven"]),
    ("쓴 글꼴", &["Hahmlet", "Yeon Sung", "Grenze Gotisch"]),
];

/// 어두운 막의 짙기. 그 뒤의 밧줄과 마을이 비친다.
const DARK: f32 = 0.45;
/// 끝 줄이 가운데에 멎어 있는 초.
const REST: f32 = 4.0;
/// 이름이 오르는 자리. 왼쪽의 밧줄을 가리지 않는다.
const ASIDE: f32 = 0.76;
/// 두 이름이 가운데에서 떨어진 거리.
const APART: f32 = 20.0;

/// `seconds`초째의 이름들.
pub fn draw(ui: &mut Ui, world: &World, seconds: f32, k: f32) {
    let veil = |ui: &mut Ui, dark: f32| ui.rect(Vec2::ZERO, ui.size, rgba(0x050308, dark), 0.0);
    veil(ui, (seconds * 0.2).min(DARK));
    let (middle, center) = (ui.size.x * ASIDE, ui.size.y / 2.0);
    let all = CREDITS as f32 * DT;
    // 첫 줄이 화면 밑에서 올라오기 시작해, 끝 줄이 가운데에 닿으면 멎는다.
    let gone = (seconds / (all - REST - FADE as f32 * DT)).min(1.0);
    let long: f32 = 84.0 + NAMES.iter().map(|(_, names)| 104.0 + 42.0 * names.len().div_ceil(2) as f32).sum::<f32>() + 190.0;
    let mut y = ui.size.y - gone * (center + (long + 20.0) * k);
    let bottom = ui.size.y;
    let seen = |y: f32| (-90.0 * k..bottom).contains(&y);
    if seen(y) {
        gilded(ui, FIRST, Vec2::new(middle, y), 84.0 * k, 1.0, Align::Center);
    }
    y += 84.0 * k;
    for (what, names) in NAMES {
        y += 62.0 * k;
        if seen(y) {
            outlined(ui, what, Vec2::new(middle, y), 21.0 * k, rgba(GOLD, 1.0), Align::Center);
        }
        y += 42.0 * k;
        for pair in names.chunks(2) {
            if seen(y) {
                let size = 25.0 * k;
                match pair {
                    [a, b] => {
                        outlined(ui, a, Vec2::new(middle - APART * k, y), size, rgba(CREAM, 1.0), Align::Right);
                        outlined(ui, b, Vec2::new(middle + APART * k, y), size, rgba(CREAM, 1.0), Align::Left);
                    }
                    _ => {
                        outlined(ui, pair[0], Vec2::new(middle, y), size, rgba(CREAM, 1.0), Align::Center);
                    }
                }
            }
            y += 42.0 * k;
        }
    }
    y += 190.0 * k;
    if seen(y) {
        gilded(ui, LAST, Vec2::new(middle, y), 40.0 * k, 1.0, Align::Center);
    }
    if world.credited() {
        // 이름이 올라오는 자리를 비켜 왼쪽 밑에 둔다.
        prompts(ui, &[("R", ""), ("Start", "넘긴다")], Vec2::new(24.0 * k, ui.size.y - 44.0 * k), 17.0 * k, ui.size.x, rgba(CREAM, 1.0), Align::Left);
    }
    // 다 오르면 어두워졌다가 시작 화면으로 간다.
    veil(ui, ((seconds - all) / (FADE as f32 * DT) + 1.0).clamp(0.0, 1.0));
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// `assets/CREDITS.md`에 적힌 만든 이와 글꼴이 빠짐없이, 그리고 그것만 올라간다.
    #[test]
    fn credits_name_everyone() {
        let text = include_str!("../assets/CREDITS.md");
        let makers = text.lines().filter(|l| l.starts_with("| ")).map(|l| l.split(" | ").nth(2).expect("셋째 칸이 만든 이다").trim());
        let makers = makers.filter(|m| !["제작", "이 저장소의 것", "직접 제작"].contains(m));
        let fonts = text.lines().filter_map(|l| l.strip_prefix("- `fonts/")?.split(['[', ']']).nth(1));
        let want: BTreeSet<&str> = makers.chain(fonts).collect();
        let shown: BTreeSet<&str> = NAMES.iter().flat_map(|(_, names)| names.iter().copied()).collect();
        assert!(want.len() > 15, "{want:?}");
        assert_eq!(shown, want);
    }
}
