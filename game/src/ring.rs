//! 무기를 바꿀 때 캐릭터를 둘러싸는 아이템 고리. 게임은 멈추지 않고, 고른 것이 앞으로 돌아온다.

use std::f32::consts::TAU;

use glam::{Vec2, Vec4};
use sim::rpg::WEAPONS;
use sim::{RING_HOLD, World};

use crate::forms;
use crate::lang::tr;
use crate::hud::{ASH, CREAM, GOLD, outlined, rgba, wand};
use crate::ui::{Align, Style, Ui};

/// 몸을 가리지 않게 앞뒤로 벌린 타원의 반지름.
const REACH: Vec2 = Vec2::new(150.0, 93.0);
/// 맨 앞에 온 받침의 지름.
const MEDAL: f32 = 72.0;
/// 고리의 가운데에서 이름표까지.
const LABEL: f32 = 146.0;
const LABEL_HEIGHT: f32 = 66.0;
/// 위에는 상태판과 지도가 있다.
const TOP: f32 = 146.0;
/// 화면의 아래쪽과, 보스의 이름과 막대가 차지한 높이.
const BOTTOM: f32 = 44.0;
const BOSS: f32 = 88.0;
const OPEN_TICKS: f32 = 10.0;
const CLOSE_TICKS: f32 = 10.0;

/// `body`는 화면에서 캐릭터가 있는 자리, `view`는 그 사람의 화면이 시작하는 곳과 크기, `t`는 두 틱 사이의 위치다.
pub fn draw(ui: &mut Ui, world: &World, i: usize, body: Vec2, view: (Vec2, Vec2), t: f32, k: f32) {
    let Some(p) = &world.players[i] else { return };
    let (weapons, chosen) = (&world.party.weapons, world.heroes[i].weapon);
    let Some(front) = weapons.iter().position(|&w| w == chosen).filter(|_| weapons.len() > 1) else { return };

    let alpha = ((p.ring as f32 - t) / CLOSE_TICKS).clamp(0.0, 1.0);
    let open = 1.0 - (1.0 - ((p.ring_age as f32 + t) / OPEN_TICKS).min(1.0)).powi(3);
    let (from, to) = (view.0, view.0 + view.1);
    let side = (REACH.x + MEDAL * 0.5) * k;
    let bottom = if world.level.floor.as_ref().is_some_and(|f| f.fighting().is_some()) { BOSS } else { BOTTOM };
    // 화면 끝에서는 고리만 안쪽으로 물러난다. 아주 작은 창에서는 자리가 모자라 `clamp`를 쓸 수 없다.
    let middle = Vec2::new(
        body.x.min(to.x - side).max(from.x + side),
        body.y.min(to.y - (LABEL + LABEL_HEIGHT + bottom) * k).max(from.y + (TOP + REACH.y + MEDAL * 0.4) * k),
    );
    // 각도 0이 맨 앞이고 다음 것은 오른쪽에 있다. 열릴 때는 감기며 퍼진다.
    let place = |angle: f32| {
        let angle = angle - (1.0 - open) * 1.6;
        (middle + Vec2::from(angle.sin_cos()) * REACH * k * open, (1.0 + angle.cos()) / 2.0)
    };

    for n in 0..48 {
        let (at, near) = place(n as f32 / 48.0 * TAU);
        let size = (2.0 + 2.0 * near) * k;
        ui.rect(at - size / 2.0, Vec2::splat(size), rgba(GOLD, alpha * (0.35 + 0.5 * near)), size / 2.0);
    }

    let step = TAU / weapons.len() as f32;
    let mut items: Vec<_> = weapons.iter().enumerate().map(|(n, &w)| (place((n as f32 - front as f32 + p.ring_spin(t)) * step), w)).collect();
    // 뒤에 있는 것부터 그려야 앞에 있는 것이 덮는다.
    items.sort_by(|((_, a), _), ((_, b), _)| a.total_cmp(b));
    let beat = ((world.tick as f32 + t) * 0.16).sin() * 0.5 + 0.5;
    for ((at, near), w) in items {
        let size = MEDAL * k * (0.56 + 0.44 * near) * open;
        let bright = 0.7 + 0.3 * near;
        let tint = Vec4::new(bright, bright, bright, alpha);
        let element = WEAPONS[w].bubble.element;
        if element.is_some() || w == chosen {
            let light = if w == chosen { 0.42 } else { 0.22 } * near.max(0.4);
            let wide = size * (1.12 + if w == chosen { 0.05 * beat } else { 0.0 });
            ui.rect(at - wide / 2.0, Vec2::splat(wide), rgba(forms::color(element), alpha * light), wide / 2.0);
        }
        ui.medal(at, size, k, tint);
        if element.is_some() {
            let gem = size * 0.56;
            ui.rect(at - gem / 2.0, Vec2::splat(gem), rgba(forms::color(element), alpha * 0.3 * bright), gem / 2.0);
        }
        let icon = size * 0.6;
        ui.icon(wand(w), at - icon / 2.0, icon, tint);
        if w == chosen {
            ui.cursor(at, size * (1.5 + 0.08 * beat), k, Vec4::new(1.0, 1.0, 1.0, alpha));
        }
    }

    let weapon = &WEAPONS[chosen];
    let (big, small) = (20.0 * k, 15.0 * k);
    let wide = ui.width(weapon.name, big).max(ui.width(weapon.about, small)) + 40.0 * k;
    // 버튼을 누르고 있으면 양옆에 화살표가 붙는다.
    let half = wide / 2.0 + 28.0 * k;
    let label = Vec2::new(middle.x.min(to.x - half).max(from.x + half), middle.y + LABEL * k);
    ui.frame(Style::Slab, label - Vec2::X * wide / 2.0, Vec2::new(wide, LABEL_HEIGHT * k), k, Vec4::new(1.0, 1.0, 1.0, alpha));
    let element = weapon.bubble.element;
    let name = tr(weapon.name);
    let (title, rest) = element.and_then(|e| Some((tr(forms::name(e)), name.strip_prefix(tr(forms::name(e)))?))).unwrap_or(("", name));
    let at = label + Vec2::new(-ui.width(weapon.name, big) / 2.0, 12.0 * k);
    let used = ui.text(title, at, big, rgba(forms::color(element), alpha), Align::Left);
    ui.text(rest, at + Vec2::X * used, big, rgba(CREAM, alpha), Align::Left);
    ui.text(weapon.about, label + Vec2::Y * 37.0 * k, small, rgba(ASH, alpha), Align::Center);
    if p.swapping > RING_HOLD {
        for (arrow, way) in [("◀", -1.0), ("▶", 1.0)] {
            let at = label + Vec2::new(way * (wide / 2.0 + (14.0 + 3.0 * beat) * k), 23.0 * k);
            outlined(ui, arrow, at, 20.0 * k, rgba(GOLD, alpha), Align::Center);
        }
    }
}
