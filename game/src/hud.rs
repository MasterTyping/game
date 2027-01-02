//! 화면 위에 겹쳐 그리는 것: 체력, 지도, 대화, 메뉴.

use glam::{Vec2, Vec2Swizzles, Vec3, Vec4};
use sim::boss::Boss;
use sim::camera::Pose;
use sim::castle::{DEPTH, Floor, Place};
use sim::crystal::light;
use sim::garden::rail::Snag;
use sim::garden::scramble::{self, Bout, READY};
use sim::garden::works::Stand;
use sim::sign::Prize;
use sim::rpg::{BAG, BAG_WIDE, BAG_CELLS, ELEMENTS, Element, Event, Hero, Party, STATS, Skill, Stat, WEAPONS, Ware};
use sim::shop::Bond;
use sim::spell::Spell;
use sim::story::{Mood, Speaker};
use sim::summit::hoist::{Press, Stage};
use sim::tips::Tip;
use sim::{Choice, DT, GRAB_RADIUS, Special, World};

use crate::{Device, door, forms, front, ring};
use crate::pads::{Binds, Deed};
use crate::render::{Rect, Split, view_rects};
use crate::lang::{fill, tr};
use crate::settings::{STEPS, Settings};
use crate::ui::{Align, Change, Icon, Style, Ui, project};

macro_rules! faces {
    (@ $name:literal $($mood:literal)*) => { [$(include_bytes!(concat!("../assets/portraits/", $name, $mood, ".png")) as &[u8]),*] };
    ($($hero:literal)*; $($beast:literal)*; $($other:literal)*; $($new:literal)*; $($folk:literal)*; $last:literal; $late:literal) => { [
        $(&faces!(@ $hero "" "_happy" "_sad" "_angry" "_shy" "_sly" "_mad" "_lost" "_eased" "_hurt"),)*
        $(&faces!(@ $beast "" "_hurt"),)*
        $(&faces!(@ $other "" "_happy" "_sad" "_angry" "_shy" "_sly" "_mad" "_lost" "_eased"),)*
        $(&faces!(@ $new "" "_happy" "_sad" "_angry" "_shy" "_sly" "_mad" "_lost" "_eased" "_hurt"),)*
        $(&faces!(@ $folk "" "_happy" "_sad" "_angry" "_shy" "_sly" "_mad" "_lost" "_eased"),)*
        &faces!(@ $last ""),
        &faces!(@ $late "" "_happy" "_sad" "_angry" "_shy" "_sly" "_mad" "_lost" "_eased"),
    ] };
}

/// 머그샷. 앞의 백 장은 사람마다 원소 다섯(없음, 흙, 바람, 불, 물)에 표정 열(`Mood`와 아픔)이고,
/// 동물 둘은 저마다 보통 얼굴과 아픈 얼굴, 그 뒤로는 사람마다 `Mood`의 차례다.
/// 끝의 일곱은 새 층의 사람들로, `assets/faces.py`로 모형을 찍은 밑그림에 먹선과 색을 입혔다. 표정은 얼굴 안쪽만 다르다. 앞의 둘은 두 주인공이라 아픈 얼굴도 있다.
const FACES: [&[&[u8]]; 34] = faces!(
    "one" "one_earth" "one_wind" "one_fire" "one_water"
    "two" "two_earth" "two_wind" "two_fire" "two_water";
    "cat" "bird";
    "shadow" "princess" "keeper" "palang" "jekkak" "golem" "cloud" "ari" "dallae" "hangyeol" "seori" "geumeum" "maru";
    "one_new" "two_new";
    "neosae" "seogi" "jangyeo" "dangmok" "greng";
    "lamps";
    "byeotnwi"
);

pub fn pictures() -> Vec<&'static [u8]> {
    FACES.concat()
}

const MOODS: usize = Mood::Eased as usize + 1;
/// 크게 다친 얼굴. `Mood` 다음 번호다.
const HURT: usize = MOODS;
pub const CAT: usize = 10 * (HURT + 1);
const SHADOW: usize = CAT + 4;
const PRINCESS: usize = SHADOW + MOODS;
const KEEPER: usize = PRINCESS + MOODS;
const PALANG: usize = KEEPER + MOODS;
const JEKKAK: usize = PALANG + MOODS;
const GOLEM: usize = JEKKAK + MOODS;
const CLOUD: usize = GOLEM + MOODS;
/// 수정 왕관과 톱니바퀴 달린 보라 망토를 걸친 공주. 눈의 자리는 `PRINCESS`와 같다.
const ARI: usize = CLOUD + MOODS;
const DALLAE: usize = ARI + MOODS;
const HANGYEOL: usize = DALLAE + MOODS;
const SEORI: usize = HANGYEOL + MOODS;
const GEUMEUM: usize = SEORI + MOODS;
const MARU: usize = GEUMEUM + MOODS;
const ONE_NEW: usize = MARU + MOODS;
const TWO_NEW: usize = ONE_NEW + HURT + 1;
const NEOSAE: usize = TWO_NEW + HURT + 1;
const SEOGI: usize = NEOSAE + MOODS;
const JANGYEO: usize = SEOGI + MOODS;
const DANGMOK: usize = JANGYEO + MOODS;
const GRENG: usize = DANGMOK + MOODS;
/// 등이 말할 때의 두 허리등. 얼굴이 아니라 표정도 없다.
const LAMPS: usize = GRENG + MOODS;
const BYEOTNWI: usize = LAMPS + 1;

/// 감정 색상환. 대화할 때 머그샷 뒤에 깔리는 색이고, 차분하면 그 사람의 색이다.
fn tint(mood: Mood, own: u32) -> u32 {
    match mood {
        Mood::Calm => own,
        Mood::Happy => 0xff9a3c,
        Mood::Sad => 0x4a7ce0,
        Mood::Angry => 0xd8342c,
        Mood::Shy => 0xf07aa8,
        Mood::Sly => 0xe8c43c,
        Mood::Mad => 0x55a83c,
        Mood::Lost => 0x9a60d8,
        Mood::Eased => 0x3cbcae,
    }
}

// shortcut: 저장 폴더는 예전 이름 `wind-castle` 그대로다, 바꾸면 예전 기록을 옮겨야 한다
pub const TITLE: &str = "마감돌";
/// 제목 밑에 함께 쓰는 영어 이름.
// shortcut: 영어 이름은 아직 임시다, 사용자가 정하면 여기와 `en.json`을 고친다
pub(crate) const SUBTITLE: &str = "The Last Stone";
pub(crate) const COLORS: [u32; 2] = [0xe8a13a, 0x62b4dc];
/// 종이에 쓰는 두 사람의 색.
pub(crate) const DYES: [u32; 2] = [0x94500c, 0x1d5270];
/// 종이에 쓰는 잉크와, 덜 중요한 글자, 눈에 띄어야 하는 글자.
pub(crate) const QUILL: u32 = 0x29170c;
pub(crate) const FADED: u32 = 0x64492b;
pub(crate) const RUST: u32 = 0x86200f;
/// 붉은 물감으로 칠한 줄에 쓰는 글자.
pub(crate) const BONE: u32 = 0xf6e8cb;
/// 종이에 긋는 `Style::Rule`의 물.
pub(crate) const SEPIA: Vec4 = Vec4::new(0.3, 0.22, 0.17, 1.0);
/// 글자의 테두리.
pub(crate) const INK: u32 = 0x08060a;
/// 뼈색. 보통 글자다.
pub(crate) const CREAM: u32 = 0xebe1cb;
/// 덜 중요한 글자.
pub(crate) const ASH: u32 = 0xb5a88f;
pub(crate) const GOLD: u32 = 0xe6bd66;
/// 눈에 띄어야 하는 안내.
pub(crate) const EMBER: u32 = 0xf0954a;
pub(crate) const RED: u32 = 0xf0503f;
pub(crate) const GREEN: u32 = 0xa5c866;
/// 체력 막대에 차 있는 피.
const BLOOD: u32 = 0x9c2015;
/// 장면 위에 바로 쓰는 제목의 위와 아래.
const LEAF: [u32; 2] = [0xf4e9cf, 0xb39a6c];

pub(crate) fn rgba(rgb: u32, alpha: f32) -> Vec4 {
    Vec3::from([16, 8, 0].map(|shift| (rgb >> shift & 255) as f32 / 255.0)).extend(alpha)
}

/// 1280×720을 기준으로 한 크기에 곱할 값.
pub(crate) fn scale(ui: &Ui) -> f32 {
    (ui.size.x / 1280.0).min(ui.size.y / 720.0).max(0.5)
}

/// 종이에 쓰는 제목. `at`은 글자의 위쪽이다.
pub(crate) fn headline(ui: &mut Ui, text: &str, at: Vec2, size: f32, shown: f32, align: Align) -> f32 {
    ui.titled(|ui| ui.initial(text, at, size, (rgba(RUST, shown), rgba(QUILL, shown)), align))
}

/// 장면 위에 바로 쓰는 제목. `at`은 글자의 위쪽이다.
pub(crate) fn gilded(ui: &mut Ui, text: &str, at: Vec2, size: f32, shown: f32, align: Align) -> f32 {
    ui.titled(|ui| {
        shade(ui, text, at, size, shown, align);
        ui.gilded(text, at, size, (rgba(LEAF[0], shown), rgba(LEAF[1], shown)), align)
    })
}

/// 버튼 그림과 하는 일을 한 줄로 늘어놓는다. `at`은 `align`에 따라 왼쪽 끝, 가운데, 오른쪽 끝이고, `wide`를 넘으면 줄인다.
pub(crate) fn prompts(ui: &mut Ui, all: &[(&str, &str)], at: Vec2, size: f32, wide: f32, color: Vec4, align: Align) {
    let near = 0.45;
    // 하는 일이 같은 버튼끼리는 붙여 놓는다.
    let gap = |what: &str| if what.is_empty() { 0.0 } else { 1.3 };
    let each = |ui: &Ui, key: &str, what: &str| if key.is_empty() { 0.0 } else { ui.key_width(key, 1.0) + near } + ui.width(what, 1.0);
    let long = all.iter().map(|(key, what)| each(ui, key, what) + gap(what)).sum::<f32>() - all.last().map_or(0.0, |(_, what)| gap(what));
    let small = size.min(wide / long);
    let mut x = at.x - long * small * match align { Align::Left => 0.0, Align::Center => 0.5, Align::Right => 1.0 };
    let y = at.y + (size - small) / 2.0;
    for (key, what) in all {
        if !key.is_empty() {
            x += ui.key(key, Vec2::new(x, y), small, color.w) + near * small;
        }
        x += outlined(ui, what, Vec2::new(x, y), small, color, Align::Left) + gap(what) * small;
    }
}

/// 원소의 옷을 입은 얼굴과 그 원소의 색. `mood`는 `Mood`의 번호이거나 `HURT`다. 새 층에서는 원소의 옷을 입지 않는다.
fn face(place: Place, element: Option<Element>, i: usize, mood: usize) -> (usize, u32) {
    if place.remade() {
        return ([ONE_NEW, TWO_NEW][i] + mood, [0xb08a4c, 0x4c7ca8][i]);
    }
    ((i * 5 + element.map_or(0, |e| e as usize + 1)) * (HURT + 1) + mood, forms::color(element))
}

/// 그림에서 두 눈의 자리와, 눈을 감을 때 끌어내리는 눈 위의 높이(두 눈 사이가 1). 사람마다 모든 표정이 같은 자리에 있다.
/// 높이가 모자라면 속눈썹이, 넘치면 눈썹이나 앞머리가 눈꺼풀에 번진다.
fn eyes(picture: usize) -> ([f32; 4], f32) {
    match picture {
        ..50 => ([0.453, 0.505, 0.626, 0.543], 0.23),
        50..CAT => ([0.405, 0.5, 0.625, 0.552], 0.23),
        SHADOW..PRINCESS => ([0.388, 0.545, 0.556, 0.547], 0.31),
        PRINCESS..KEEPER | ARI..DALLAE => ([0.416, 0.533, 0.646, 0.578], 0.208),
        KEEPER..PALANG => ([0.298, 0.450, 0.479, 0.454], 0.23),
        DALLAE..HANGYEOL => ([0.252, 0.543, 0.392, 0.545], 0.3),
        HANGYEOL..SEORI => ([0.203, 0.547, 0.375, 0.545], 0.3),
        SEORI..ONE_NEW => ([0.300, 0.536, 0.431, 0.540], 0.3),
        ONE_NEW..TWO_NEW => ([0.306, 0.501, 0.466, 0.491], 0.2),
        TWO_NEW..NEOSAE => ([0.360, 0.602, 0.504, 0.582], 0.2),
        NEOSAE..SEOGI => ([0.381, 0.506, 0.635, 0.506], 0.2),
        SEOGI..JANGYEO => ([0.371, 0.494, 0.564, 0.491], 0.2),
        JANGYEO..DANGMOK => ([0.413, 0.539, 0.594, 0.513], 0.2),
        DANGMOK..GRENG => ([0.413, 0.405, 0.558, 0.405], 0.2),
        // 앞머리가 눈 바로 위까지 내려와 조금만 끌어내린다.
        BYEOTNWI.. => ([0.331, 0.529, 0.555, 0.529], 0.12),
        // 뼈의 눈구멍은 감기지 않는다.
        GRENG.. => ([0.487, 0.529, 0.635, 0.490], 0.0),
        PALANG..JEKKAK => ([0.433, 0.6, 0.642, 0.603], 0.45),
        JEKKAK..GOLEM => ([0.388, 0.505, 0.56, 0.505], 0.2),
        // 외눈이라 두 번째 눈은 금테의 끝에 둔다.
        GOLEM..CLOUD => ([0.54, 0.675, 0.385, 0.675], 0.6),
        _ => ([0.384, 0.544, 0.559, 0.546], 0.31),
    }
}

/// 눈썹, 눈, 입이 차례로 움직이기 시작하는 때와 저마다 걸리는 시간(초).
const STARTS: [f32; 3] = [0.0, 0.08, 0.16];
const LONG: f32 = 0.36;
/// 눈은 새 눈으로 반쯤 바뀌는 때에 가장 많이 감긴다. 끝까지 감으면 눌린 그림이 드러난다.
const SHUT: f32 = STARTS[1] + LONG / 2.0;
const LID: f32 = 0.8;

/// 새 표정이 되기 시작한 지 `time`초가 지난 얼굴. 다 바뀌었으면 `None`.
fn change(time: f32) -> Option<Change> {
    let ease = |part: f32| part.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * part.clamp(0.0, 1.0));
    let end = STARTS[2] + LONG;
    // 감을 때가 뜰 때보다 빠르다.
    let lid = if time < SHUT { 1.0 - (SHUT - time) / 0.09 } else { 1.0 - (time - SHUT) / 0.17 };
    let sway = ease(time / SHUT) * ease((end - time) / (end - SHUT));
    (time < end).then(|| Change { parts: STARTS.map(|start| ease((time - start) / LONG)), blink: LID * ease(lid), nod: 0.012 * sway, tilt: 0.014 * sway })
}

/// 종이 테두리에 붙인 머그샷과 뒤에 까는 색. `at`과 `size`는 그림의 자리이고 틀은 그 바깥에 두른다.
/// `turn`은 바뀌기 전의 그림과 색, 바뀌는 모습이다.
fn portrait(ui: &mut Ui, (picture, back): (usize, u32), turn: Option<((usize, u32), Change)>, at: Vec2, size: f32, unit: f32) {
    let edge = 6.0 * unit;
    let color = turn.as_ref().map_or(rgba(back, 1.0), |((_, from), c)| rgba(*from, 1.0).lerp(rgba(back, 1.0), c.parts[0]));
    let shade = |light: f32| (color * light).with_w(1.0);
    ui.rect(at, Vec2::splat(size), shade(0.13), 0.0);
    ui.rect(at + size * 0.04, Vec2::splat(size * 0.92), shade(0.5), size);
    match turn {
        Some(((from, _), change)) => {
            // 새 층의 두 주인공은 앞머리가 눈을 덮어, 눈을 감기면 머리카락까지 눌린다.
            let blink = if (ONE_NEW..NEOSAE).contains(&picture) { 0.0 } else { change.blink };
            ui.face([from, picture], at, Vec2::splat(size), eyes(picture), Change { blink, ..change });
        }
        None => ui.picture(picture, at, Vec2::splat(size), 0.0, Vec4::ONE),
    }
    ui.frame(Style::Slot, at.round() - edge, Vec2::splat(size.round() + edge * 2.0), unit, Vec4::ONE);
}

/// 연출의 검은 띠 하나가 화면에서 차지하는 높이. 16:9에서 가운데가 2.2:1이 된다.
const BAR: f32 = 0.095;

/// 규칙이 모르는 것 가운데 화면에 필요한 것.
pub struct Screen<'a> {
    pub settings: &'a Settings,
    /// 두 사람이 지금 입고 있는 원소의 옷.
    pub worn: [Option<Element>; 2],
    /// 연출의 검은 띠가 들어온 정도.
    pub bars: f32,
    /// 방의 첫인상이나 놀이 중의 비추기에 상태판과 지도가 자리를 비킨 정도.
    pub away: f32,
    /// 규칙이 멈춘 틱들과 그 길이. `fx::notices`와 같다.
    pub held: &'a [(u32, u32)],
    /// 시작 화면에서 날아온 뒤 문 앞의 구름이 걷힌 정도.
    pub clear: f32,
}

/// `views`는 `Frame`과 같다. 장면을 바꾸는 막의 밑에 깔릴 것의 수를 돌려준다.
#[allow(clippy::too_many_arguments)]
pub fn draw(ui: &mut Ui, world: &World, views: &[(Pose, Rect)], split: Split, t: f32, devices: [Option<Device>; 2], beasts: [bool; 2], app: Screen) -> usize {
    let k = scale(ui);
    let pad = &app.settings.pad;
    let players: Vec<usize> = (0..2).filter(|&i| world.players[i].is_some()).collect();
    let hidden = world.finished.is_some() && world.place().last() && world.talk.is_none();
    // 위아래로 나눈 화면에서는 저마다 제 화면 위에 띄운다.
    let second = views.get(1).filter(|_| split.stacked).map(|&(_, (at, _))| at);
    if let [(_, (_, first)), (_, (at, _))] = views {
        let axis = if split.stacked { Vec2::Y } else { Vec2::X };
        let middle = (*first + *at).dot(axis) / 2.0;
        ui.frame(Style::Seam, axis * (middle - 4.5 * k), axis * 9.0 * k + axis.yx() * ui.size, k, Vec4::ONE);
    }
    let first = ui.quads.len();
    for (n, &(pose, (at, size))) in views.iter().enumerate() {
        let spot = |point| project(pose, (at, size), point);
        let inside = |p: &Vec2| (at.x..at.x + size.x).contains(&p.x) && (at.y..at.y + size.y).contains(&p.y);
        over_enemies(ui, world, t, k, |p| spot(p).filter(inside));
        if world.talk.is_none() && world.menu.is_none() {
            over_folks(ui, world, k, pose.eye.y, |p| spot(p).filter(inside));
            caught(ui, world, devices, pad, (t, k), |p| spot(p).filter(inside));
        }
        notices(ui, world, t, k, |p| spot(p).filter(inside));
        // 한 화면이면 두 사람의 안내를 모두 여기에 띄운다.
        let mine = if views.len() == 1 { &players[..] } else { players.get(n).map_or(&[][..], std::slice::from_ref) };
        if !world.paused() && app.bars == 0.0 {
            mine.iter().filter_map(|&i| world.tip(i)).for_each(|tip| target(ui, &tip, pose, (at, size), k));
        }
        for &i in mine.iter().filter(|_| !world.paused()) {
            if let Some((over, press)) = sim::summit::calls(world, i) {
                if let Some(spot) = spot(over).filter(inside) {
                    hoisting(ui, world, (i, press), &buttons(devices[i], pad).spell, (spot, at.y), k);
                }
            } else if let Some(p) = world.players[i].as_ref().filter(|p| p.ring > 0)
                && let Some(body) = spot(p.prev_pos.lerp(p.pos, t) + Vec3::Y * 0.5)
            {
                ring::draw(ui, world, i, body, (at, size), t, k);
            } else {
                // 고리의 이름표와 같은 자리에 뜬다.
                // 한 화면에서도 서로 겹치지 않게 1P는 왼쪽 절반, 2P는 오른쪽 절반에 띄운다.
                let (at, size) = if mine.len() == 2 { view_rects(ui.size, Split { open: 1.0, stacked: false })[i] } else { (at, size) };
                offer(ui, world, i, devices[i], pad, at, size, k);
            }
        }
    }
    if let [Some(a), Some(b)] = &world.players
        && !world.paused()
        && world.finished.is_none()
    {
        for (n, &(pose, rect)) in views.iter().enumerate() {
            // 제 화면에는 동료만, 함께 보는 화면에는 밖으로 나간 사람만 띄운다.
            for (i, p) in [a, b].into_iter().enumerate().filter(|&(i, _)| views.len() == 1 || i != n) {
                partner(ui, i, app.worn[i], (p.prev_pos.lerp(p.pos, t), a.pos.distance(b.pos)), pose, rect, (views.len() == 1, world.place()), k);
            }
        }
    }
    if let Some(bell) = rolling(world)
        && !world.paused()
    {
        for (n, &(pose, rect)) in views.iter().enumerate() {
            chaser(ui, world, bell, pose, rect, players.get(n).copied().filter(|_| views.len() > 1), k);
        }
    }
    // 메뉴의 종이가 덮는 동안에는 상태판과 지도가 그 뒤로 비어져 나오지 않게 한다.
    let hidden = hidden || world.menu.is_some();
    let panels = ui.quads.len();
    for &i in players.iter().filter(|_| !hidden) {
        let top = second.filter(|_| i == 1).map_or(0.0, |at| at.y);
        status(ui, world, i, app.worn[i], beasts[i], devices[i], app.settings, top, t, k);
    }
    match &world.level.floor {
        _ if players.is_empty() || hidden => {}
        // 상점은 방 하나라 지도가 없고, 바깥의 시계도 멈춰 있다.
        Some(floor) if floor.place == Place::Shop => {}
        Some(floor) => {
            match world.bout() {
                Some(bout) => tally(ui, bout, players[0], k),
                None => map(ui, world, floor, second.is_some(), k),
            }
            if let Some(boss) = floor.fighting().filter(|_| world.menu.is_none() && world.talk.is_none()) {
                rival(ui, world, boss, k);
            }
        }
        None => progress(ui, world, k),
    }
    // 비추는 동안에는 상태판과 지도가 위로 비켜나며 사라진다.
    let gone = app.bars.max(if world.menu.is_none() { app.away } else { 0.0 });
    if gone > 0.0 {
        ui.quads[panels..].iter_mut().for_each(|q| q.at.y -= 70.0 * k * gone);
        ui.fade_from(first, 1.0 - gone);
    }
    if app.bars > 0.0 {
        let high = ui.size.y * BAR * app.bars;
        ui.bar(true, high, k);
        ui.bar(false, high, k);
    }
    if world.cheering() || !world.paused() && app.bars == 0.0 {
        // 기뻐하는 동안에는 얼굴을 가리지 않게 위쪽 띠 바로 밑에 띄우고, 띠가 걷히면 놀던 화면의 자리로 내린다. 화면이 나뉘면 저마다의 화면으로 갈라져 간다.
        for (n, &(_, (at, size))) in views.iter().enumerate() {
            let mine = if views.len() == 1 { &players[..] } else { players.get(n).map_or(&[][..], std::slice::from_ref) };
            learned(ui, world, mine, devices, pad, (at - Vec2::Y * ui.size.y * 0.18 * app.bars, size), (app.held, t), k);
        }
    }
    if world.talk.is_some() {
        talk(ui, world, app.worn, devices, pad, k);
    } else if world.menu.is_some() {
        menu(ui, world, devices, app.settings, k);
    } else if let Some(time) = world.finished.filter(|_| world.place().last()) {
        if world.place() == Place::Summit { crate::credits::draw(ui, world, world.since(time), k) } else { credits(ui, world, world.since(time), k) }
    } else if app.bars == 0.0 {
        banner(ui, world, &players, devices, k);
        shout(ui, world, app.worn, k);
    }
    let under = ui.quads.len();
    let Some(c) = world.curtain().filter(|c| !c.room) else { return under };
    // 문의 밑에 시작 화면의 제목과 같은 글자로 가는 곳을 쓴다.
    let name = world.title(c.to);
    let size = (84.0 * k).min(ui.size.x * 0.9 / ui.titled(|ui| ui.width(name, 1.0)));
    front::heading(ui, name, Vec2::new(ui.size.x / 2.0, ui.size.y * 0.84 - size * 0.6), size, door::named(&c, 1.0) * app.clear);
    under
}

/// 지금 그리는 방에 있는지. 예전 층은 모두 그린다.
fn here(world: &World, p: Vec3) -> bool {
    world.room().is_none_or(|n| world.level.floor.as_ref().is_some_and(|f| f.room(p) == n))
}

/// 이만큼(m) 떨어지면 화면 안에 있는 동료의 머리 위에도 표를 띄운다.
const APART: f32 = 9.0;
/// 바로 옆에 있으면 화면 밖이어도 띄우지 않는다.
const BESIDE: f32 = 5.0;

/// 떨어진 동료가 어디에 얼마나 멀리 있는지. 화면 밖이면 가장자리에서 그쪽을 가리킨다.
#[allow(clippy::too_many_arguments)]
fn partner(ui: &mut Ui, i: usize, worn: Option<Element>, (at, far): (Vec3, f32), pose: Pose, rect: Rect, (shared, place): (bool, Place), k: f32) {
    let aside = place.remade();
    // 함께 보는 화면에서 지도의 밑으로 몸이 보이면, 상태판의 높이에 있어도 밖으로 나간 것이 아니다.
    let past = match project(pose, rect, at).filter(|_| shared) {
        Some(p) => (rect.0 + Vec2::Y * 138.0 * k - p).max(p - rect.0 - rect.1).max_element() / (30.0 * k),
        None => 1.0,
    };
    if past <= 0.0 {
        return;
    }
    // 위에는 상태판과 지도가 있다.
    let (low, high) = (rect.0 + Vec2::new(52.0, 212.0) * k, rect.0 + rect.1 - Vec2::new(52.0, 84.0) * k);
    let (mut spot, out) = beacon(pose, rect, at + Vec3::Y * 1.9, (low, high));
    // 바로 등 뒤의 짝을 가리킬 때는 발밑에 선 제 몸을 덮지 않게 비킨다.
    let side = rect.0.x + rect.1.x / 2.0 + 110.0 * k;
    if aside && out.is_some() && spot.y > high.y - 1.0 && (side - 220.0 * k..side).contains(&spot.x) {
        spot.x = side;
    }
    // 화면이 나뉘고 합쳐지는 동안에는 놓을 자리가 없다.
    if out.is_none() && (shared || far < APART) || far < BESIDE || high.cmple(low).any() {
        return;
    }
    let (inner, angle) = settle(spot, out, (low, high), k);
    // 다가오거나 화면에 들어오는 만큼 옅어진다.
    let shown = past.min((far - BESIDE) / 1.5).min(((far - APART) / 1.5).max(1.0 - inner)).clamp(0.0, 1.0);
    let size = (25.0 - 8.0 * inner) * k;
    let (picture, back) = face(place, worn, i, Mood::Calm as usize);
    let middle = spot - Vec2::Y * size * 1.5 * inner;
    let corner = middle - size * 0.86;
    ui.rect(corner, Vec2::splat(size * 1.72), (rgba(back, 1.0) * 0.34).with_w(shown), size);
    ui.picture(picture, corner, Vec2::splat(size * 1.72), size, Vec4::ONE.with_w(shown));
    ui.pin(middle, size, angle, Vec4::ZERO, rgba(COLORS[i], shown));
    // 가리키는 쪽의 반대편에 거리를 적은 조각을 단다.
    let text = format!("{far:.0}m");
    let tag = Vec2::new(ui.width(&text, 14.0 * k) + 17.0 * k, 21.0 * k);
    let over = ((angle.sin() - 0.45) / 0.1).clamp(0.0, 1.0);
    let label = middle + Vec2::new(-tag.x / 2.0, size * 1.16 - (size * 2.32 + tag.y) * over);
    ui.frame(Style::Tag, label, tag, k, Vec4::ONE.with_w(shown));
    ui.text(&text, label + Vec2::new(tag.x / 2.0, 2.0 * k), 14.0 * k, rgba(CREAM, shown), Align::Center);
}

/// 표가 화면의 가장자리에서 안으로 들어온 정도(0~1)와, 뾰족한 쪽의 각. 안에서는 밑의 것을 가리킨다. 드나들 때 표가 튀지 않고 돌아선다.
fn settle(spot: Vec2, out: Option<f32>, (low, high): (Vec2, Vec2), k: f32) -> (f32, f32) {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    let inner = if out.is_some() { 0.0 } else { crate::smooth(((spot - low).min(high - spot).min_element() / (56.0 * k)).clamp(0.0, 1.0)) };
    let away = spot - (low + high) / 2.0;
    let edge = out.unwrap_or(away.y.atan2(away.x));
    (inner, edge + ((FRAC_PI_2 - edge + PI).rem_euclid(TAU) - PI) * inner)
}

/// 지금 사람을 뒤쫓아 구르는 큰 종의 가운데.
fn rolling(world: &World) -> Option<Vec3> {
    use sim::{belfry, clock};
    let floor = world.level.floor.as_ref()?;
    match (world.place(), world.room()?, floor.clock.peal.great, floor.belfry.peal.great) {
        (Place::Clock, clock::BELFRY, great @ clock::belfry::Great::Rolling(_), _) => Some(clock::belfry::center(great)),
        (Place::Belfry, belfry::PEAL, _, great @ belfry::slope::Great::Rolling(_)) => Some(belfry::slope::center(great).0),
        _ => None,
    }
}

/// 뒤쫓는 큰 종이 화면 밖이면 가장자리에서 그쪽을 가리키고, 가까울수록 커진다. `who`가 없으면 가장 뒤처진 사람에게서 잰다.
#[allow(clippy::too_many_arguments)]
fn chaser(ui: &mut Ui, world: &World, bell: Vec3, pose: Pose, rect: Rect, who: Option<usize>, k: f32) {
    let near = world.players.iter().enumerate().filter(|(i, _)| who.is_none_or(|w| w == *i)).filter_map(|(_, p)| p.as_ref().filter(|p| p.active()));
    // 옛 탑의 종은 동쪽으로만 구르고, 새 종탑의 종은 탑을 감아 돈다.
    let gap = |p: Vec3| if world.place() == Place::Belfry { p.distance(bell) } else { p.x - bell.x };
    let Some(far) = near.map(|p| gap(p.pos) - sim::clock::belfry::ROUND).filter(|far| *far > 0.0).min_by(f32::total_cmp) else { return };
    let (spot, Some(angle)) = beacon(pose, rect, bell, (rect.0 + Vec2::new(60.0, 212.0) * k, rect.0 + rect.1 - Vec2::new(60.0, 62.0) * k)) else { return };
    // 가까울수록 크고 밝다.
    let near = 1.0 - (far / 16.0).clamp(0.0, 1.0);
    let size = (26.0 + 18.0 * near) * k;
    ui.pin(spot, size, angle, rgba(INK, 1.0), rgba(RED, 1.0));
    let (gold, unit) = (rgba(0xe2ae52, 1.0), size / 30.0);
    let mut part = |x: f32, y: f32, w: f32, h: f32, round: f32| ui.rect(spot + Vec2::new(x - w / 2.0, y - h / 2.0) * unit, Vec2::new(w, h) * unit, gold, round * unit);
    part(0.0, -14.0, 7.0, 7.0, 3.5);
    part(0.0, -3.0, 18.0, 20.0, 8.0);
    part(0.0, 7.0, 28.0, 5.0, 2.5);
    part(0.0, 12.5, 7.0, 7.0, 3.5);
}

/// 월드의 점을 `low`와 `high` 사이에 가둔 자리와, 거기에 담기지 않으면 그 점이 있는 쪽(화면의 각).
fn beacon(pose: Pose, rect: Rect, point: Vec3, (low, high): (Vec2, Vec2)) -> (Vec2, Option<f32>) {
    if let Some(p) = project(pose, rect, point).filter(|p| p.cmpge(low).all() && p.cmple(high).all()) {
        return (p, None);
    }
    let look = (pose.target - pose.eye).normalize();
    let right = look.cross(Vec3::Y).normalize_or(Vec3::X);
    let to = point - pose.eye;
    // 등 뒤에 있으면 옆으로 돌아보게 한다. 곧장 뒤이면 아래를 가리킨다.
    let (deep, side) = (to.dot(look), Vec2::new(to.dot(right), -to.dot(right.cross(look))));
    let middle = (low + high) / 2.0;
    let aim = if deep > 0.1 { project(pose, rect, point).map_or(side, |p| p - middle) } else { Vec2::new(side.x, side.y.abs().max(-deep * 0.35)) };
    let aim = aim.try_normalize().unwrap_or(Vec2::Y);
    let room = (high - low) / 2.0;
    let reach = (room / aim.abs().max(Vec2::splat(1e-4))).min_element();
    (middle + aim * reach, Some(aim.y.atan2(aim.x)))
}

/// 다친 적의 머리 위에 남은 체력을 보여 준다.
fn over_enemies(ui: &mut Ui, world: &World, t: f32, k: f32, spot: impl Fn(Vec3) -> Option<Vec2>) {
    for e in world.level.enemies.iter().filter(|e| e.alive && here(world, e.pos)) {
        let part = e.hp / sim::rpg::enemy(e.kind).0;
        if part < 1.0
            && let Some(p) = spot(e.prev_pos.lerp(e.pos, t) + Vec3::Y * 1.3)
        {
            ui.gauge(p - Vec2::new(32.0, 6.0) * k, Vec2::new(64.0, 12.0) * k, part, rgba(BLOOD, 1.0), k);
        }
    }
}

/// 아직 안 들은 이야기가 있는 이웃의 머리 위에 느낌표를 띄운다.
fn over_folks(ui: &mut Ui, world: &World, k: f32, eye: f32, spot: impl Fn(Vec3) -> Option<Vec2>) {
    // 우물 마당의 발코니에서는 바닥에 선 이웃의 것이 바닥돌을 뚫고 엉뚱한 자리에 뜬다.
    let near = |y: f32| world.place() != Place::Well || (eye - y).abs() < 9.0;
    for folk in world.level.floor.iter().flat_map(|f| &f.folks).filter(|f| world.has_news(f.who) && near(f.pos.y)) {
        // 째깍은 키가 크고 머리 위로 불이 솟는다.
        let high = match folk.who { Speaker::Boss(Place::Clock) => 4.6, Speaker::Boss(Place::Roof) => 2.8, Speaker::Boss(Place::Belfry) => 2.3, Speaker::Greng => 2.9, Speaker::Gatekeeper => 2.0, _ => 3.6 };
        if let Some(p) = spot(folk.pos + Vec3::Y * high) {
            ui.medal(p + Vec2::Y * 20.0 * k, 40.0 * k, k, Vec4::ONE);
            ui.text("!", p + Vec2::Y * 6.0 * k, 25.0 * k, rgba(RUST, 1.0), Align::Center);
        }
    }
    // 서기가 상에 놓은 덮개를 아직 다 챙기지 않았다.
    if let Some(p) = [0, 1].iter().find(|&&n| world.cover(n) == Some(false)).filter(|_| world.place() == Place::Well && near(0.0)).and_then(|&n| spot(sim::well::LAID_OUT[n] + Vec3::Y * 1.0)) {
        ui.medal(p + Vec2::Y * 20.0 * k, 40.0 * k, k, Vec4::ONE);
        ui.text("!", p + Vec2::Y * 6.0 * k, 25.0 * k, rgba(RUST, 1.0), Align::Center);
    }
}

/// 너새의 그물에 걸린 사람의 머리 위에서 뛰기 버튼이 눌렸다 떼였다 한다. 누를 때마다 그물이 헐거워진다.
fn caught(ui: &mut Ui, world: &World, devices: [Option<Device>; 2], pad: &Binds, (t, k): (f32, f32), spot: impl Fn(Vec3) -> Option<Vec2>) {
    let nets = world.level.floor.iter().flat_map(|f| &f.props).filter(|p| sim::garden::nest::net(p));
    for (i, p) in nets.filter_map(|q| Some((q.holds?, world.players[q.holds?].as_ref()?))) {
        if let Some(at) = spot(p.prev_pos.lerp(p.pos, t) + Vec3::Y * 2.7) {
            let down = if (world.tick / 8).is_multiple_of(2) { 0.0 } else { 6.0 };
            glyphs(ui, &[], &[&buttons(devices[i], pad).jump], at + Vec2::Y * (down - 40.0) * k, 22.0 * k, 1.0);
        }
    }
}

/// 남탑 꼭대기의 장치 앞에서 누를 버튼. 누르는 것은 버튼이 눌렸다 떼였다 하고, 쥐는 것은 쥔 주먹과 눌린 버튼이, 놓는 것은 편 손과 떠오른 버튼이 알린다.
fn hoisting(ui: &mut Ui, world: &World, (i, press): (usize, Press), key: &str, (at, top): (Vec2, f32), k: f32) {
    let beat = (world.tick / 8).is_multiple_of(2);
    let (marks, down): (&[Mark], f32) = match press {
        Press::Tap => (&[], if beat { 0.0 } else { 6.0 }),
        Press::Hold => (&[Mark::Hand(true)], 5.0),
        Press::Let => (&[Mark::Hand(false)], if beat { -8.0 } else { -4.0 }),
    };
    // 둘이 함께 하는 것만 짧게 적는다.
    let works = &world.level.floor.as_ref().expect("층 안이다").summit.hoist;
    let about = match (works.stage, press) {
        (Stage::Cover, _) => "짝의 등에 덮개를 씌운다",
        (Stage::Grip, Press::Hold) => "함께 쥔다",
        (Stage::Grip, _) => "함께 놓는다",
        // 내려오는 길의 창가에서 저마다 하나씩이다.
        (Stage::After, _) => ["굳은 손을 내민다", "고개를 숙인다"][i],
        _ => "",
    };
    // 상태판과 지도의 밑에 깔리지 않게 그 아래로 내린다.
    let at = at.with_y(at.y.max(top + if about.is_empty() { 228.0 } else { 262.0 } * k));
    glyphs(ui, marks, &[key], at + Vec2::Y * (down - 40.0) * k, 22.0 * k, 1.0);
    outlined(ui, about, at - Vec2::Y * 92.0 * k, 20.0 * k, rgba(CREAM, 1.0), Align::Center);
}

/// 피해를 적은 수가 비켜 앉는 자리. 글자 크기의 배수다. 잇따른 수와 한 틱에 함께 난 수(`twins`번째)가 서로 덮지 않게 네 자리를 돌아 쓴다.
fn seat(tick: u32, twins: usize) -> Vec2 {
    [Vec2::new(-0.9, 0.0), Vec2::new(0.9, -0.3), Vec2::new(-0.9, -1.2), Vec2::new(0.9, -1.5)][(tick as usize / 5 + twins) % 4]
}

/// 피해와 회복을 그 자리에서 떠오르는 숫자로 보여 준다.
fn notices(ui: &mut Ui, world: &World, t: f32, k: f32, spot: impl Fn(Vec3) -> Option<Vec2>) {
    let nest = sim::garden::nest::here(world);
    for (nth, n) in world.notices.iter().enumerate() {
        let (text, color, size) = match n.event {
            Event::Pop(_) | Event::Spent { .. } | Event::Crash(_) | Event::Pick | Event::Coin | Event::Key | Event::Fanfare | Event::Slip | Event::Sleep | Event::Kick | Event::Bounce(_) | Event::Faint | Event::Learned(_) | Event::Whistle | Event::Secret | Event::Cast(_) | Event::Blast | Event::Uncork | Event::Cue(_) | Event::Fizzle | Event::Guarded | Event::Saved | Event::Shatter { .. } | Event::Unseal { .. } | Event::Struck | Event::Heave | Event::Thud(_) | Event::Snapped => continue,
            Event::Bought => ("잘 쓰게.".into(), CREAM, 26.0),
            Event::Weak(d) => (format!("{d:.0}"), EMBER, 38.0),
            Event::Downed => ("격추!".into(), GOLD, 40.0),
            Event::Broken => ("무너졌다!".into(), GOLD, 36.0),
            Event::Damage(d) => (format!("{d:.0}"), CREAM, 24.0),
            Event::Hurt(d) => (format!("-{d:.0}"), RED, 28.0),
            Event::Heal(h) => (format!("+{h:.0}"), GREEN, 28.0),
            Event::LevelUp => ("레벨 업!".into(), GOLD, 34.0),
            Event::Knock(hits) => (fill("{0}번!", &[&hits]), CREAM, 26.0),
            Event::Prize(prize, relay) => {
                let extra = if relay > 0 { fill("  +{0}냥", &[&relay]) } else { String::new() };
                let prize = match prize {
                    Prize::Coins(coins) => fill("동전 {0}냥", &[&coins]),
                    Prize::Xp(xp) => fill("경험치 {0}", &[&xp]),
                    Prize::Point => tr("성장 +1").into(),
                };
                let tube = if world.place() == Place::Roof { format!("{}  ", tr("바람 대롱")) } else { String::new() };
                (tube + &prize + &extra, GOLD, 34.0)
            }
            Event::Locked(_) => (String::new(), CREAM, 24.0),
        };
        let age = (world.tick - n.tick) as f32 + t;
        let part = age / n.event.ticks() as f32;
        // 너새는 몸이 가늘어 몸 앞에 뜬 수가 줄을 쥔 손까지 덮는다. 머리 위로 올린다.
        let high = if nest && matches!(n.event, Event::Damage(_) | Event::Weak(_)) { 3.2 } else { 1.2 };
        let Some(mut p) = spot(n.pos + Vec3::Y * (high + part * 1.4)) else { continue };
        let shown = (2.0 - part * 2.0).min(1.0);
        // 크게 튀어나왔다가 제 크기로 앉는다.
        let mut size = size;
        if let Event::Damage(_) | Event::Weak(_) | Event::Hurt(_) = n.event {
            // 다친 수는 다친 사람 위에 그대로 둔다. 어긋나면 다른 사람이 다친 것으로 읽힌다.
            if !matches!(n.event, Event::Hurt(_)) {
                let twins = world.notices[..nth].iter().filter(|m| m.tick == n.tick && matches!(m.event, Event::Damage(_) | Event::Weak(_))).count();
                p += seat(n.tick, twins) * size * k;
            }
            size *= 1.0 + 0.5 * (1.0 - age / 7.0).max(0.0).powi(2);
        }
        if let Event::Locked(skill) = n.event {
            let marks: Vec<Mark> = [Mark::Lock].into_iter().chain(need(skill)).collect();
            glyphs(ui, &marks, &[], p, size * k, shown);
        } else if color == GOLD {
            gilded(ui, &text, p, size * k, shown, Align::Center);
        } else {
            outlined(ui, &text, p, size * k, rgba(color, shown), Align::Center);
        }
    }
}

/// 글 대신 놓는 그림.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mark {
    Lock,
    Sheet(Icon),
    /// 변신은 고양이의 얼굴로 알린다.
    Beast,
    /// 쥔 주먹이면 참, 편 손이면 거짓.
    Hand(bool),
}

/// 두 사람이 함께 보는 원소의 그림.
fn emblem(element: Element) -> Icon {
    match element {
        Element::Earth => Icon::Earth,
        Element::Wind => Icon::Wind,
        Element::Fire => Icon::Fire,
        Element::Water => Icon::Water,
    }
}

/// 아직 없는 능력을 알리는 그림. 그림이 없는 능력도 있다.
fn need(skill: Skill) -> Option<Mark> {
    match skill {
        Skill::Beast => Some(Mark::Beast),
        _ => ELEMENTS.into_iter().find(|e| e.skill() == skill).map(|e| Mark::Sheet(emblem(e))),
    }
}

/// 잠긴 층의 문 앞에 띄울 자물쇠와, 아직 되찾지 못한 원소들.
fn missing(to: Place, party: &Party) -> Vec<Mark> {
    let wanted = [(Place::Garden, Element::Wind), (Place::Clock, Element::Fire), (Place::Crystal, Element::Water)];
    let left = wanted.into_iter().filter(|(place, _)| to == Place::Heart && !party.cleared.contains(place));
    [Mark::Lock].into_iter().chain(left.map(|(_, element)| Mark::Sheet(emblem(element)))).collect()
}

/// 배운 능력을 쓰는 버튼. 구르거나 내려찍는 것은 1P뿐이고, 2P는 새가 되어 난다.
fn button(skill: Skill, i: usize, b: &Buttons) -> Option<&str> {
    Some(match (skill, i) {
        (Skill::WallKick | Skill::DoubleJump, _) => &b.jump,
        (Skill::Beast, 0) => &b.roll,
        (Skill::Pound, 1) => return None,
        (Skill::Beast | Skill::Hook | Skill::Pound, _) => &b.special,
        (Skill::Dash, _) => &b.dash,
        (Skill::Wind | Skill::Water | Skill::Earth | Skill::Fire, _) => &b.spell,
    })
}

/// 그림과 버튼을 글 없이 한 줄로 늘어놓는다. `at`은 위쪽 가운데다.
fn glyphs(ui: &mut Ui, marks: &[Mark], keys: &[&str], at: Vec2, size: f32, shown: f32) {
    let gap = size * 0.5;
    // 얼굴은 받침까지 있어 더 크다.
    let side = |mark: &Mark| size * if *mark == Mark::Beast { 2.5 } else { 1.7 };
    let wide = marks.iter().map(|mark| side(mark) + gap).sum::<f32>() + keys.iter().map(|key| ui.key_width(key, size) + gap).sum::<f32>() - gap;
    let mut x = at.x - wide / 2.0;
    let tint = Vec4::ONE.with_w(shown);
    if wide > 0.0 {
        ui.frame(Style::Slab, Vec2::new(x - size * 0.85, at.y - size * 0.85), Vec2::new(wide + size * 1.7, size * 2.9), size / 24.0, tint);
    }
    for mark in marks {
        let side = side(mark);
        let corner = Vec2::new(x, at.y + (size * 1.2 - side) / 2.0);
        match mark {
            Mark::Sheet(icon) => ui.icon(*icon, corner, side, tint),
            Mark::Beast => {
                ui.medal(corner + side / 2.0, side, size / 24.0, tint);
                let (at, wide) = (corner + side * 0.13, Vec2::splat(side * 0.74));
                ui.rect(at, wide, rgba(0xd8b27a, shown), side);
                ui.crop(CAT, Vec4::new(0.09, 0.0, 0.88, 0.79), at, wide, side, tint);
            }
            Mark::Hand(shut) => {
                // 손등과 손가락 넷, 엄지. 쥐면 손가락이 짧게 접힌다.
                let part = |x: f32, y: f32| corner + Vec2::new(x, y) * side;
                let (ink, skin) = (rgba(INK, shown), rgba(0xe9c79c, shown));
                let tall = if *shut { 0.20 } else { 0.46 };
                let fingers = [(0.20, 0.06), (0.36, 0.0), (0.52, 0.02), (0.68, 0.10)];
                for (grow, color) in [(0.035, ink), (0.0, skin)] {
                    let mut pad = |x: f32, y: f32, wide: f32, high: f32| ui.rect(part(x - grow, y - grow), Vec2::new(wide + grow * 2.0, high + grow * 2.0) * side, color, (wide.min(high) * 0.45 + grow) * side);
                    pad(0.20, 0.46, 0.62, 0.48);
                    fingers.iter().for_each(|&(x, low)| pad(x, 0.52 - tall + low * if *shut { 0.3 } else { 1.0 }, 0.13, tall + 0.12));
                    if *shut { pad(0.16, 0.62, 0.42, 0.15) } else { pad(0.04, 0.48, 0.22, 0.15) }
                }
            }
            Mark::Lock => {
                let part = |x: f32, y: f32| corner + Vec2::new(x, y) * side;
                ui.panel(part(0.27, 0.05), Vec2::new(0.46, 0.7) * side, Vec4::ZERO, rgba(INK, shown), 0.17 * side, 0.23 * side);
                ui.panel(part(0.30, 0.08), Vec2::new(0.40, 0.7) * side, Vec4::ZERO, rgba(FADED, shown), 0.10 * side, 0.20 * side);
                ui.panel(part(0.14, 0.42), Vec2::new(0.72, 0.54) * side, rgba(0x9a7a48, shown), rgba(INK, shown), 0.05 * side, 0.08 * side);
                ui.rect(part(0.44, 0.56), Vec2::new(0.12, 0.26) * side, rgba(INK, shown), 0.06 * side);
            }
        }
        x += side + gap;
    }
    for key in keys {
        x += ui.key(key, Vec2::new(x, at.y), size, shown) + gap;
    }
}

/// 배운 능력은 둘이 함께 얻으므로, 구슬에서 멀리 있는 사람의 화면에도 띄운다. 두루마리가 풀렸다가 도로 말린다.
#[allow(clippy::too_many_arguments)]
fn learned(ui: &mut Ui, world: &World, mine: &[usize], devices: [Option<Device>; 2], pad: &Binds, (at, size): Rect, (held, t): (&[(u32, u32)], f32), k: f32) {
    // 지붕길에서는 차고 오를 벽의 윗면을 가리지 않게 아래에 편다. 배우는 장면에서는 몸이 아래에 있다.
    let mut p = at + Vec2::new(size.x / 2.0, size.y * if world.place() == Place::Roof && !world.paused() { 0.78 } else { 0.3 });
    for n in &world.notices {
        let Event::Learned(skill) = n.event else { continue };
        // 기뻐하느라 규칙이 멈춘 동안에도 풀린다.
        let still: u32 = held.iter().filter(|h| n.tick <= h.0).map(|h| h.1).sum();
        let left = n.event.ticks() as f32 - (world.tick - n.tick) as f32 - t;
        let (open, fade) = unrolled((world.tick - n.tick + still) as f32 + t, left);
        // 버튼이 없는 사람의 줄은 비워 두지 않는다.
        let keys: Vec<_> = mine.iter().filter_map(|&i| Some((i, button(skill, i, &buttons(devices[i], pad))?.to_owned()))).collect();
        let wide = Vec2::new((460.0 * k).min(size.x), (88.0 + 34.0 * keys.len() as f32) * k);
        let top = p.y - 24.0 * k;
        ui.scroll(Vec2::new(p.x - wide.x / 2.0, top), wide, open, k, Vec4::ONE.with_w(fade));
        // 아직 풀리지 않은 데의 글자는 보이지 않는다.
        let shown = |low: f32| ((top + wide.y * open - 8.0 * k - low) / (12.0 * k)).clamp(0.0, 1.0) * fade;
        // 다시 만드는 층에서는 사람의 모습 그대로 구르고 난다.
        let name = if skill == Skill::Beast && world.place() == Place::Roof { "구르기와 활공" } else { skill.name() };
        headline(ui, name, p, 34.0 * k, shown(p.y + 40.0 * k), Align::Center);
        p.y += 52.0 * k;
        for (i, key) in &keys {
            let i = *i;
            let who = if mine.len() > 1 { ["1P", "2P"][i] } else { "" };
            prompts(ui, &[("", who), (key.as_str(), "")], p, 20.0 * k, wide.x, rgba(DYES[i], shown(p.y + 26.0 * k)), Align::Center);
            p.y += 34.0 * k;
        }
        p.y += 48.0 * k;
    }
}

/// 뜬 지 `age`틱이 지났고 `left`틱 남은 두루마리가 풀린 정도와 비치는 정도. 끝까지 풀리며 한 번 출렁이고, 다 말린 다음에 사라진다.
fn unrolled(age: f32, left: f32) -> (f32, f32) {
    let p = (age / 34.0).max(0.0);
    let open = 1.0 - (-4.6 * p).exp() * (p * 5.4).cos();
    let shut = crate::smooth((left / 26.0).clamp(0.0, 1.0));
    (open.clamp(0.0, 1.03) * shut, (age / 6.0).clamp(0.0, 1.0) * (left / 9.0).clamp(0.0, 1.0))
}

/// 밝은 배경 위에서도 읽히게 어두운 테두리를 두른다. 종이에 쓰는 어두운 글자에는 두르지 않는다.
pub(crate) fn outlined(ui: &mut Ui, text: &str, at: Vec2, size: f32, color: Vec4, align: Align) -> f32 {
    if color.truncate().dot(Vec3::new(0.3, 0.6, 0.1)) > 0.45 {
        shade(ui, text, at, size, color.w, align);
    }
    ui.text(text, at, size, color, align)
}

fn shade(ui: &mut Ui, text: &str, at: Vec2, size: f32, shown: f32, align: Align) {
    let far = size * 0.06;
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        ui.text(text, at + Vec2::new(x, y) * far, size, rgba(INK, shown), align);
    }
}

/// 지하실에서 되찾는 두 사람의 이름.
const NAMES: [&str; 2] = ["버팀", "매듭"];

/// 맞은 것이 상태판에 남는 틱.
const JOLT: f32 = 30.0;

/// 이 사람이 방금 잃은 체력과 그 뒤의 틱. 방울에서 나온 무적은 맞은 것이 아니다.
fn struck(world: &World, i: usize, t: f32) -> Option<(f32, f32)> {
    let since = sim::INVULNERABLE_TICKS.checked_sub(world.players[i].as_ref()?.invulnerable)?;
    world.notices.iter().find_map(|n| match n.event {
        Event::Hurt(harm) if (world.tick - n.tick).abs_diff(since) <= 1 => Some((harm, since as f32 + t)),
        _ => None,
    }).filter(|b| b.1 < JOLT)
}

/// 1P는 왼쪽 위, 2P는 오른쪽 위. `top`은 그 사람의 화면이 시작하는 높이다.
#[allow(clippy::too_many_arguments)]
fn status(ui: &mut Ui, world: &World, i: usize, worn: Option<Element>, beast: bool, device: Option<Device>, settings: &Settings, top: f32, t: f32, k: f32) {
    let (hero, pad): (&Hero, _) = (&world.heroes[i], &settings.pad);
    let blow = struck(world, i, t);
    // 맞은 사람의 판이 덜컥인다.
    let jolt = blow.filter(|_| !settings.calm).map_or(0.0, |(_, age)| (1.0 - age / 20.0).max(0.0) * 9.0 * (age * 1.7 + 0.8).sin());
    // 2P의 것은 거울에 비친 자리에 둔다.
    let place = |x: f32, y: f32, wide: f32| Vec2::new(if i == 0 { x * k } else { ui.size.x - (x + wide) * k } + jolt * k, top + (y + jolt * 0.4) * k);
    const WIDE: f32 = 236.0;
    let (face_at, left) = (place(34.0, 32.0, 76.0), place(126.0, 11.0, WIDE));
    let element = world.element(i);
    let more = world.covers(i) || world.elements(i).count() > 1;
    let high = if element.is_none() { 122.0 } else if more { 186.0 } else { 160.0 };
    ui.frame(Style::Slab, place(8.0, 8.0, 380.0), Vec2::new(380.0, high) * k, k, Vec4::ONE);
    let part = hero.hp / hero.max_hp();
    let hurt = part <= 0.25 || blow.is_some();
    let (picture, back) = face(world.place(), worn, i, if hurt { HURT } else { Mood::Calm as usize });
    // 동물 그림에는 원소의 옷이 없으므로 옷을 입었으면 얼굴을 그대로 둔다.
    portrait(ui, (if beast && worn.is_none() && !world.place().remade() { CAT + i * 2 + usize::from(hurt) } else { picture }, back), None, face_at, 76.0 * k, k);

    outlined(ui, &format!("{}P", i + 1), left + Vec2::new(2.0, 13.0) * k, 20.0 * k, rgba(DYES[i], 1.0), Align::Left);
    // 지하실에서 이름이 밝혀지면 상태판에도 새겨진다. 새기는 동안 그만큼 레벨이 비켜난다.
    let carved = world.engraved();
    let name = if carved > 0.0 { outlined(ui, tr(NAMES[i]), left + Vec2::new(36.0, 14.0) * k, 18.0 * k, rgba(DYES[i], carved), Align::Left) + 8.0 * k } else { 0.0 };
    outlined(ui, &format!("Lv {}", world.party.level), left + Vec2::new(36.0, 15.0) * k + Vec2::X * name * carved, 17.0 * k, rgba(QUILL, 1.0), Align::Left);
    if hero.points > 0 {
        let call = fill("성장 {0}", &[&hero.points]);
        prompts(ui, &[(&buttons(device, pad).sheet, &call)], left + Vec2::new(WIDE - 2.0, 15.0) * k, 17.0 * k, (WIDE - 100.0) * k, rgba(RUST, 1.0), Align::Right);
    }
    // 위험할 때는 달아올랐다 식는다.
    let beat = if part <= 0.25 { 0.5 + 0.5 * (world.tick as f32 * 0.16).sin() } else { 0.0 };
    let color = rgba(if part > 0.5 || beat > 0.0 { BLOOD } else { 0xc8561c }, 1.0).lerp(rgba(0xe0482c, 1.0), beat);
    ui.gauge(left + Vec2::new(0.0, 38.0) * k, Vec2::new(WIDE, 22.0) * k, part, color, k);
    if let Some((harm, age)) = blow {
        // 방금 잃은 만큼이 하얗게 남았다가 줄어든다.
        let (inset, lost) = (Vec2::new(4.0, 5.0) * k, harm.min(hero.max_hp() - hero.hp) / hero.max_hp() * (1.0 - age / JOLT).min(1.0));
        let room = WIDE * k - inset.x * 2.0;
        ui.rect(left + Vec2::new(room * part, 38.0 * k) + inset, Vec2::new(room * lost, 22.0 * k - inset.y * 2.0), rgba(0xffe6c8, 0.9), 0.0);
    }
    let label = format!("{:.0} / {:.0}", hero.hp.ceil(), hero.max_hp());
    outlined(ui, &label, left + Vec2::new(WIDE / 2.0, 41.0) * k, 15.0 * k, rgba(CREAM, 1.0), Align::Center);
    let xp = world.party.xp as f32 / world.party.goal() as f32;
    ui.gauge(left + Vec2::new(6.0, 62.0) * k, Vec2::new(WIDE - 12.0, 7.0) * k, xp, rgba(0xa8812f, 1.0), k * 0.7);
    ui.icon(arm(i, hero.weapon), left + Vec2::new(2.0, 74.0) * k, 26.0 * k, Vec4::ONE);
    let used = outlined(ui, WEAPONS[hero.weapon].names[i], left + Vec2::new(34.0, 78.0) * k, 17.0 * k, rgba(QUILL, 1.0), Align::Left);
    if world.party.weapons.len() > 1 {
        // 긴 버튼 이름은 무기 이름을 덮지 않게 줄인다.
        let room = (WIDE - 34.0 - 10.0) * k - used;
        prompts(ui, &[(&buttons(device, pad).swap, "")], left + Vec2::new(WIDE - 2.0, 80.0) * k, 14.0 * k, room, rgba(FADED, 1.0), Align::Right);
    }
    if let Some(element) = element {
        arts(ui, world, i, element, &buttons(device, pad), left + Vec2::Y * 106.0 * k, WIDE * k, k);
    }
}

/// 배운 원소와 지금 고른 스킬. `at`은 왼쪽 위다.
/// 옛 성에는 덩굴이 없다. 석공의 밧줄에 널을 끼운 다리다.
fn spell_name(world: &World, spell: Spell) -> &'static str {
    if spell == Spell::Vine && world.place() == Place::Keep { "줄다리" } else { spell.name() }
}

#[allow(clippy::too_many_arguments)]
fn arts(ui: &mut Ui, world: &World, i: usize, element: Element, b: &Buttons, at: Vec2, wide: f32, k: f32) {
    let mut x = 10.0;
    let known: Vec<Element> = world.elements(i).collect();
    for &e in &known {
        let chosen = e == element;
        let size = if chosen { 19.0 } else { 11.0 };
        let middle = at + Vec2::new(x, 11.0) * k;
        if chosen {
            ui.panel(middle - 12.5 * k, Vec2::splat(25.0 * k), Vec4::ZERO, rgba(QUILL, 1.0), 1.5 * k, 12.5 * k);
        }
        ui.panel(middle - size * k / 2.0, Vec2::splat(size * k), rgba(forms::color(Some(e)), if chosen { 1.0 } else { 0.7 }), rgba(QUILL, 1.0), k, size * k / 2.0);
        x += 21.0;
    }
    let spell = Spell::of(element, i);
    // 다시 쓸 수 있을 때까지는 흐리다.
    let ready = world.players[i].as_ref().is_some_and(|p| p.spell_wait == 0);
    let name = at + Vec2::new(x + 4.0, 2.0) * k;
    let used = outlined(ui, spell_name(world, spell), name, 18.0 * k, rgba(QUILL, if ready { 1.0 } else { 0.45 }), Align::Left);
    let end = at + Vec2::new(wide - 2.0 * k, 0.0);
    prompts(ui, &[(&b.spell, "")], end + Vec2::Y * 4.0 * k, 14.0 * k, end.x - name.x - used - 8.0 * k, rgba(FADED, 1.0), Align::Right);
    let partner = spell_name(world, Spell::of(element, 1 - i));
    let mut more: Vec<(&str, &str)> = vec![];
    if world.covers(i) {
        more.push((&b.other, partner));
    }
    if known.len() > 1 {
        more.push((&b.next, ""));
    }
    if !more.is_empty() {
        prompts(ui, &more, end + Vec2::Y * 32.0 * k, 14.0 * k, wide - 4.0 * k, rgba(FADED, 1.0), Align::Right);
    }
}

/// `who`가 드는 무기의 그림.
pub(crate) fn arm(who: usize, weapon: usize) -> Icon {
    use Icon::*;
    [
        [SwordPlain, SwordFan, SwordEarth, SwordHopper, SwordStar, SwordWind, SwordFire, SwordWater],
        [StaffPlain, StaffFan, StaffEarth, StaffHopper, StaffStar, StaffWind, StaffFire, StaffWater],
    ][who][weapon]
}

/// 가 본 방만 밝힌다. 숨은 상점은 찾기 전에는 그리지 않는다. 낮은 화면에서는 `aside`로 구석에 둔다.
fn map(ui: &mut Ui, world: &World, floor: &Floor, aside: bool, k: f32) {
    let size = Vec2::new(360.0, 62.0) * k;
    let at = Vec2::new((ui.size.x - size.x) * if aside { 1.0 } else { 0.5 } - if aside { 34.0 * k } else { 0.0 }, 32.0 * k);
    ui.frame(Style::Slab, at - 24.0 * k, size + Vec2::new(48.0, 82.0) * k, k, Vec4::ONE);
    // 떨어진 방들로 된 층에서는 지금 있는 방만 크게 그린다.
    let here = world.room().filter(|_| floor.tall);
    let ([west, east], [north, south]) = match here {
        // 둥근 무대는 깊이도 폭만큼이다.
        Some(room) => {
            let [west, east] = floor.span(room);
            let round = floor.stage.center.filter(|&c| floor.room(c) == room);
            ([west, east], round.map_or(world.level.deep(room), |c| [c.z - (east - west) / 2.0, c.z + (east - west) / 2.0]))
        }
        None => ([floor.west(), floor.east()], [-DEPTH, DEPTH]),
    };
    let small = 22.0 * k;
    let spot = |p: Vec3| {
        let part = Vec2::new((p.x - west) / (east - west), (p.z - north) / (south - north));
        at + part.clamp(Vec2::ZERO, Vec2::ONE) * size
    };
    let dot = |ui: &mut Ui, p: Vec3, wide: f32, color: u32| {
        ui.frame(Style::Blot, spot(p) - wide * k / 2.0, Vec2::splat(wide * k), k, rgba(color, 1.0));
    };
    let ground = match floor.place {
        Place::Hub | Place::Garden | Place::Rooms | Place::Shop | Place::Roof | Place::Well | Place::Belfry | Place::Keep | Place::Steeple | Place::Summit => 0x8f9660,
        Place::Clock => 0xa8784a,
        Place::Crystal | Place::Glass => 0x7d9a98,
        Place::Heart => 0x86779a,
        Place::Throne => 0x9a7788,
    };
    for n in (0..floor.visited.len()).filter(|&n| here.is_none_or(|h| h == n)) {
        let pair = floor.span(n);
        let (a, b) = (spot(Vec3::new(pair[0], 0.0, north)), spot(Vec3::new(pair[1], 0.0, south)));
        let (a, wide) = (a + 1.5 * k, b - a - 3.0 * k);
        if floor.visited[n] {
            ui.frame(Style::Land, a, wide, k, rgba(ground, 1.0));
        } else {
            ui.rect(a, wide, rgba(QUILL, 0.14), 1.5 * k);
            ui.text("?", a + Vec2::new(wide.x / 2.0, 18.0 * k), 24.0 * k, rgba(QUILL, 0.55), Align::Center);
        }
    }
    let seen = |p: &Vec3| floor.visited[floor.room(*p)] && here.is_none_or(|h| floor.room(*p) == h);
    floor.coins.iter().filter(|p| seen(p)).for_each(|&p| dot(ui, p, 6.0, 0x5e3806));
    let ripe = world.level.fruits.iter().filter(|f| f.ripe_at <= world.tick).map(|f| f.pos);
    let foes = world.level.enemies.iter().filter(|e| e.alive).map(|e| e.pos);
    let mark = |ui: &mut Ui, icon: Icon, p: Vec3, tint: Vec4| ui.icon(icon, spot(p) - small / 2.0, small, tint);
    let exit = world.level.at(world.level.length() - 1.0);
    if !matches!(floor.place, Place::Hub | Place::Well) && floor.last.is_none() && seen(&exit) {
        mark(ui, Icon::Door, exit, Vec4::ONE);
    }
    for door in floor.doors.iter().filter(|d| world.level.shown(d) && (!floor.tall || seen(&d.pos))) {
        let tint = if door.to.open(&world.party) { Vec4::ONE } else { Vec4::ONE.with_w(0.4) };
        mark(ui, if door.to == Place::Shop { Icon::Home } else if world.party.cleared.contains(&door.to) { Icon::Star } else { Icon::Door }, door.pos, tint);
    }
    for passage in &floor.passages {
        let tint = if world.passable(passage) { Vec4::ONE } else { Vec4::ONE.with_w(0.4) };
        passage.ends.iter().map(|e| e.0).filter(seen).for_each(|p| mark(ui, Icon::Door, p, tint));
    }
    for (n, p) in floor.camps.iter().enumerate().filter(|(_, p)| seen(p)) {
        let tint = if floor.camp == Some(n) { Vec4::ONE } else { Vec4::ONE.with_w(0.45) };
        mark(ui, Icon::Flag, *p, tint);
    }
    // 과일은 많아서 작게 찍는다.
    ripe.filter(seen).for_each(|p| ui.icon(Icon::Berry, spot(p) - small * 0.32, small * 0.64, Vec4::ONE));
    foes.filter(seen).for_each(|p| mark(ui, Icon::Foe, p, Vec4::ONE));
    floor.key.iter().filter(|p| seen(p)).for_each(|&p| mark(ui, Icon::Key, p, Vec4::ONE));
    people(ui, world, k, spot);

    let line = at + Vec2::new(0.0, 73.0) * k;
    // 동전이 들어올 때마다 톡 부푼다.
    let fresh = world.notices.iter().filter(|n| n.event == Event::Coin).map(|n| world.tick - n.tick).min().map_or(0.0, |age| 1.0 - (age as f32 / 10.0).min(1.0));
    ui.icon(Icon::Coin, line - Vec2::new(0.0, 2.0) * k - fresh * 4.0 * k, (24.0 + fresh * 8.0) * k, Vec4::ONE);
    let purse = ui.text(&world.party.purse.to_string(), line + Vec2::new(30.0, -fresh * 3.0) * k, (18.0 + fresh * 6.0) * k, rgba(QUILL, 1.0), Align::Left);
    // 빚을 진 동안에는 어디서든 남은 빚이 보인다.
    let debt = world.party.debt;
    if debt > 0 {
        ui.text(&fill("빚 {0}", &[&debt]), line + Vec2::new(48.0 * k + purse, 0.0), 18.0 * k, rgba(RUST, 1.0), Align::Left);
    }
    ui.text(&clock(world.time()), line + Vec2::new(358.0, 0.0) * k, 18.0 * k, rgba(FADED, 1.0), Align::Right);
}

/// 보스의 이름, 체력, 약점.
fn rival(ui: &mut Ui, world: &World, boss: &Boss, k: f32) {
    let size = Vec2::new(720.0, 20.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, ui.size.y - 36.0 * k);
    ui.frame(Style::Haze, at - Vec2::new(80.0, 74.0) * k, size + Vec2::new(160.0, 130.0) * k, k, Vec4::ONE);
    ui.gauge(at, size, boss.hp / boss.max, rgba(if boss.shield > 0 || boss.guard { 0x7d72a8 } else if boss.open() { 0xe09a2c } else { BLOOD }, 1.0), k);
    // 단계가 바뀌는 자리
    for (n, turn) in boss.turns().iter().enumerate() {
        // 크게 모습을 바꾸는 자리는 굵다.
        let wide = if boss.changes().contains(&(n as u32 + 1)) { 4.0 } else { 1.5 } * k;
        ui.rect(at + Vec2::new(size.x * turn - wide / 2.0, 3.0 * k), Vec2::new(wide, size.y - 6.0 * k), rgba(LEAF[0], 0.8), 0.0);
    }
    let line = at - Vec2::Y * 28.0 * k;
    gilded(ui, boss.name(), line + Vec2::new(4.0 * k, 0.0), 22.0 * k, 1.0, Align::Left);
    let step = fill("{0} / {1}단계", &[&(boss.phase + 1), &sim::boss::STEPS]);
    outlined(ui, &step, line + Vec2::new(size.x - 4.0 * k, 4.0 * k), 17.0 * k, rgba(CREAM, 1.0), Align::Right);
    if boss.grip > 0.0 {
        // 나는 동안 버티는 힘. 다 깎으면 떨어진다.
        let wide = Vec2::new(240.0, 9.0) * k;
        ui.gauge(at + Vec2::new((size.x - wide.x) / 2.0, -44.0 * k), wide, boss.grip / boss.grip_max.max(1.0), rgba(0x6cb4cc, 1.0), k * 0.8);
    }
    // 아직 없는 원소를 알려 주면 찾아 헤맨다.
    if !world.party.weapons.iter().any(|&w| WEAPONS[w].bubble.element == Some(boss.weakness())) {
        return;
    }
    // 동작마다 약점이 바뀌는 모습에서는 들어야 할 원소가 크게 보인다.
    let side = if boss.kind == Place::Throne && boss.form() == 3 { 52.0 } else { 34.0 } * k;
    let middle = at + Vec2::new(size.x + 14.0 * k + side / 2.0, 8.0 * k);
    ui.medal(middle, side * 1.45, k, Vec4::ONE);
    ui.icon(emblem(boss.weakness()), middle - side / 2.0, side, Vec4::ONE);
}

/// 시험 코스는 길이 하나라 어디까지 왔는지만 보여 준다.
fn progress(ui: &mut Ui, world: &World, k: f32) {
    let size = Vec2::new(360.0, 8.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, 30.0 * k);
    ui.gauge(at, size, 0.0, Vec4::ONE, k * 0.8);
    let level = &world.level;
    people(ui, world, k, |p| at + Vec2::new(level.progress(p) / level.length(), 0.5) * size);
}

fn people(ui: &mut Ui, world: &World, k: f32, spot: impl Fn(Vec3) -> Vec2) {
    for (i, p) in world.players.iter().enumerate() {
        let Some(p) = p else { continue };
        let at = spot(p.pos);
        // 짙은 잉크로 두른 물감 방울
        for (size, color) in [(20.0, INK), (13.0, COLORS[i])] {
            ui.frame(Style::Blot, at - size / 2.0 * k, Vec2::splat(size * k), k, rgba(color, 1.0));
        }
    }
}

/// 별씨 다툼의 점수와 남은 시간, 셈과 결과. 혼자면 빈자리는 도깨비불의 것이다.
fn tally(ui: &mut Ui, bout: &Bout, first: usize, k: f32) {
    let mid = ui.size.x / 2.0;
    let names = [0, 1].map(|i| if bout.wisp.is_some() && i != first { "도깨비불" } else { ["1P", "2P"][i] });
    let at = Vec2::new(mid - 210.0 * k, 20.0 * k);
    ui.frame(Style::Slab, at, Vec2::new(420.0, 92.0) * k, k, Vec4::ONE);
    for i in 0..2 {
        let x = mid + [-130.0, 130.0][i] * k;
        ui.text(names[i], Vec2::new(x, at.y + 20.0 * k), 16.0 * k, rgba(DYES[i], 1.0), Align::Center);
        headline(ui, &bout.score[i].to_string(), Vec2::new(x, at.y + 36.0 * k), 36.0 * k, 1.0, Align::Center);
    }
    let left = bout.left().min(scramble::LONG).div_ceil(60);
    ui.text(&clock(left * 60), Vec2::new(mid, at.y + 32.0 * k), 30.0 * k, rgba(if left <= 10 && !bout.over() { RUST } else { QUILL }, 1.0), Align::Center);
    let spot = Vec2::new(mid, ui.size.y * 0.3);
    if bout.age < READY {
        gilded(ui, &(READY - bout.age).div_ceil(60).to_string(), spot, 120.0 * k, 1.0, Align::Center);
    } else if bout.age < READY + 45 {
        gilded(ui, "시작!", spot, 96.0 * k, 1.0 - (bout.age - READY) as f32 / 45.0, Align::Center);
    } else if bout.over() {
        let text = bout.winner().map_or("비겼다!".to_owned(), |i| fill("{0} 승리!", &[&names[i]]));
        gilded(ui, &text, spot, 72.0 * k, 1.0, Align::Center);
    }
}

fn clock(tick: u32) -> String {
    let seconds = (tick as f32 * DT) as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// 문, 이웃, 공, 가게의 놀이 앞에 서면 누를 버튼을 그림으로 알려 준다. 값을 치르는 물건과 계약만 글로 적는다.
fn offer(ui: &mut Ui, world: &World, i: usize, device: Option<Device>, pad: &Binds, at: Vec2, size: Vec2, k: f32) {
    let (Some(floor), Some(p)) = (&world.level.floor, &world.players[i]) else { return };
    let Buttons { special: key, attack, jump, roll, spell, .. } = &buttons(device, pad);
    let show = |ui: &mut Ui, marks: &[Mark], keys: &[&str]| glyphs(ui, marks, keys, at + Vec2::new(size.x / 2.0, size.y - 64.0 * k), 24.0 * k, 1.0);
    if let Some(trip) = world.trip() {
        // 곧 만날 것을 피하는 버튼. 종은 짝의 길이므로 먼저 알린다.
        let hint = match trip.next(i) {
            _ if trip.riders[i].lost > 0 => None,
            _ if trip.bell(i).is_some() => Some(attack.as_str()),
            Some((ahead, snag)) if (-1.0..15.0).contains(&ahead) => match snag {
                Snag::Gap(_) => Some(jump.as_str()),
                Snag::Beam => Some(roll.as_str()),
                Snag::Thorn => Some(if trip.aside(i) < 0 { "◀" } else { "▶" }),
                Snag::Grille => None,
            },
            _ => None,
        };
        return show(ui, &[], hint.as_slice());
    }
    if sim::glass::gallery::before_glass(world, i) {
        return show(ui, &[], &[&buttons(device, pad).dash]);
    }
    if let Some(bout) = world.bout().filter(|b| !b.over()) {
        return show(ui, &[], (bout.age < READY).then_some(attack.as_str()).as_slice());
    }
    if let Some(stand) = world.stand_by(i) {
        let (name, about, call) = match stand {
            Stand::Rail => ("쇠 활주로", "나무를 감고 풀밭까지 내려간다. 종을 치면 짝의 길이 열린다", "올라타기"),
            Stand::Duel => ("별씨 다툼", "떨어지는 별씨를 더 많이 줍는 쪽이 이긴다. 공격으로 밀치면 상대가 흘린다", if world.bout().is_some() { "다시 겨루기" } else { "겨루기" }),
        };
        let waits = world.calling(i);
        let call = if waits { "짝을 기다린다" } else { call };
        return card(ui, name, about, (if waits { "" } else { key }, call), true, at, size, k);
    }
    if let Some(n) = sim::well::grasp(world, i) {
        return card(ui, ["둥근 덮개", "모난 덮개"][n], "짝의 등에 맞는 덮개다. 빈 걸이에 걸고 간다", (key, "챙기기"), true, at, size, k);
    }
    if let Some(door) = world.level.door(p.pos) {
        if door.to.open(&world.party) {
            show(ui, &[Mark::Sheet(if door.to == Place::Shop && floor.place != Place::Shop { Icon::Home } else { Icon::Door })], &[key]);
        } else {
            show(ui, &missing(door.to, &world.party), &[]);
        }
        return;
    }
    // 단지의 바람이 부는 동안에는 이야기보다 답이 먼저다.
    let ready = p.active() && p.ground.is_some();
    if ready && (world.asked(p.pos).is_some() || world.jar(p.pos).is_some()) || world.neighbor(p.pos).is_some() {
        show(ui, &[], &[key]);
        return;
    }
    if let Some((n, _)) = floor.passage(p.pos).filter(|_| ready) {
        let door = &floor.passages[n];
        if world.passable(door) {
            show(ui, &[Mark::Sheet(Icon::Door)], &[key]);
        } else {
            // 그림이 없는 능력은 그 능력을 쓰는 버튼으로 알린다.
            let skill = door.skill.filter(|&s| !world.can(s));
            let marks: Vec<Mark> = [Mark::Lock].into_iter().chain(skill.and_then(need)).collect();
            let b = buttons(device, pad);
            let hint = skill.filter(|_| marks.len() == 1).and_then(|s| button(s, i, &b));
            show(ui, &marks, hint.as_slice());
        }
        return;
    }
    if let Some(trick) = floor.trick.filter(|_| p.active() && floor.offer(p.pos, &world.party).is_none()) {
        let near = |at: Vec3| (p.pos - at).with_y(0.0).length();
        if floor.keep == Place::Hub && near(sim::shop::PIT) < 4.6 {
            if trick.dice.free(i, world.solo()) {
                show(ui, &[], &[attack, jump]);
            }
            return;
        }
        if floor.keep == Place::Clock && near(sim::shop::KEYS) < sim::shop::KEY_REACH {
            // 덧문이 닫혔거나 바늘을 잡고 있는 동안에는 누를 것이 없다.
            if trick.hand.shut == 0 && (trick.off > 0 || trick.hand.grip == 0) {
                show(ui, &[], &[spell]);
            }
            return;
        }
        if world.at_glass(p.pos) || world.at_chest(p.pos).is_some() {
            show(ui, &[], &[key]);
            return;
        }
        if let Some(bond) = world.at_altar(p.pos) {
            let about = "한 번뿐인 절반 값. 빚을 갚거나 보스를 이길 때까지 과일은 절반만 듣는다";
            let waits = trick.pact.seals[i] > 0;
            let call = match bond {
                Bond::Read => "조건 듣기",
                _ if waits => "짝의 손을 기다린다",
                Bond::Sign => "누른 채 서명하기",
                Bond::Void => "누른 채 계약 물리기",
                Bond::Pay => &fill("누른 채 {0}냥 갚기", &[&world.party.debt]),
            };
            let able = bond != Bond::Pay || world.party.purse >= world.party.debt;
            let call = if able { call.to_owned() } else { fill("{0}냥 모자라요", &[&(world.party.debt - world.party.purse)]) };
            card(ui, "그믐의 외상 계약", about, (if waits { "" } else { key }, &call), able, at, size, k);
            return;
        }
        if floor.keep == Place::Throne && trick.robes.now().is_some() {
            if world.errand(i).is_some() {
                show(ui, &[], &[key]);
            }
            return;
        }
    }
    let Some(good) = floor.offer(p.pos, &world.party) else {
        match world.ball_near(p.pos, p.facing).filter(|_| ready) {
            Some((_, true)) if p.ride.is_some() => show(ui, &[], &[key, jump]),
            Some(_) => show(ui, &[], &[key]),
            None => {
                let deeds = handy(world, i);
                let b = buttons(device, pad);
                let label = |d: &Deed| match d {
                    Deed::Jump => b.jump.as_str(),
                    Deed::Attack => &b.attack,
                    Deed::Special => &b.special,
                    Deed::Spell => &b.spell,
                    Deed::Next => &b.next,
                    Deed::Dash => &b.dash,
                    _ => &b.other,
                };
                // 짝의 몫이면 장치 위의 표만 남긴다. 고른 원소가 다르면 바꾸는 버튼부터 보인다.
                if let Some(spell) = world.tip(i).filter(|_| deeds.is_empty()).and_then(|t| t.spell).filter(|&s| world.own(i, s)) {
                    let element = spell.element();
                    let cast = if Spell::of(element, i) == spell { &b.spell } else { &b.other };
                    if world.element(i) == Some(element) {
                        show(ui, &[], &[cast]);
                    } else {
                        show(ui, &[Mark::Sheet(emblem(element))], &[&b.next, cast]);
                    }
                }
                if !deeds.is_empty() {
                    // 원소를 바꿀 때는 무엇으로 바꿀지도 보인다. 여기서 바꿀 것은 물뿐이다.
                    let water = deeds.contains(&Deed::Next).then_some(Mark::Sheet(Icon::Water));
                    show(ui, water.as_slice(), &deeds.iter().map(label).collect::<Vec<_>>());
                }
            }
        }
        return;
    };
    let (name, about) = ware(good.ware, floor.place.remade());
    let price = floor.price(good, &world.party);
    let enough = world.party.purse >= price;
    // 모자라면 버튼이 사라지고 값이 붉어진다.
    card(ui, name, about, (key, &fill("{0}냥", &[&price])), enough, at, size, k);
}

/// 알리는 장치의 위에 뜨는 표. 화면 밖이면 가장자리에서 그쪽을 가리킨다.
fn target(ui: &mut Ui, tip: &Tip, pose: Pose, rect: Rect, k: f32) {
    let (low, high) = (rect.0 + Vec2::new(44.0, 210.0) * k, rect.0 + rect.1 - Vec2::new(44.0, 190.0) * k);
    // 화면이 나뉘고 합쳐지는 동안에는 놓을 자리가 없다.
    if high.cmple(low).any() {
        return;
    }
    let (p, away) = beacon(pose, rect, tip.at + Vec3::Y * 1.6, (low, high));
    let (_, angle) = settle(p, away, (low, high), k);
    ui.pin(p, 19.0 * k, angle, rgba(0xc9ad7c, 1.0), rgba(RUST, 1.0));
    match tip.spell.map(|s| emblem(s.element())) {
        Some(icon) => ui.icon(icon, p - 12.0 * k, 24.0 * k, Vec4::ONE),
        None => { ui.text("!", p - Vec2::Y * 13.0 * k, 23.0 * k, rgba(RUST, 1.0), Align::Center); }
    }
}

/// 물건의 이름과 하는 일.
/// `own`이면 우물 마당의 식구들이 내놓은 살림이다.
fn ware(ware: Ware, own: bool) -> (&'static str, &'static str) {
    match ware {
        Ware::Basket if own => ("그물 씌운 바구니", "이정표의 등을 켤 때마다 먹고 체력을 절반 채운다"),
        Ware::Cake if own => ("꿀 바른 빵", "둘 다 성장 점수를 하나 얻는다"),
        Ware::Lens => ("돋보기", "숨은 발판의 윤곽이 보인다"),
        Ware::Boots => ("용수철 장화", "더 높이 뛴다"),
        Ware::Basket => ("과일 바구니", "과일이 1.5배로 회복시킨다"),
        Ware::Cake => ("힘나는 케이크", "둘 다 성장 점수를 하나 얻는다"),
        Ware::Weapon(w) => (WEAPONS[w].title, WEAPONS[w].about),
    }
}

/// 층의 장치 앞에서 `i`가 누를 것. 태엽, 거울과 얼릴 빛, 상자, 고리, 첫 적의 차례로 먼저 맞는 것이다.
fn handy(world: &World, i: usize) -> Vec<Deed> {
    let (Some(floor), Some(p)) = (&world.level.floor, world.players[i].as_ref().filter(|p| p.active())) else { return vec![] };
    if p.hook.is_some() {
        return vec![Deed::Jump];
    }
    // 태엽은 바늘과 종에 탄 채 뛰면서도 감는다.
    let springs = if world.place() == Place::Belfry { [sim::belfry::drum::calls(world, i), false] } else { crate::clock::springs(world, i) };
    if springs != [false; 2] {
        return [Deed::Spell, Deed::Other].into_iter().zip(springs).filter_map(|(d, on)| on.then_some(d)).collect();
    }
    // 옛 성의 널다리와 매달린 방은 뛰어 찍는다. 2P는 뛰어내린 무게로 밟는다.
    if sim::keep::court::strikes(world, i) {
        return if i == 0 { vec![Deed::Jump, Deed::Special] } else { vec![Deed::Jump] };
    }
    if p.ground.is_none() {
        return vec![];
    }
    if let Some(call) = sim::glass::flume::call(world, i) {
        use sim::glass::flume::Call;
        return vec![match call { Call::Strike => Deed::Attack, Call::Dash => Deed::Dash, Call::Hop => Deed::Jump }];
    }
    // 뿌리가 든 돌에 뿌릴 물
    if sim::glass::rose::thirsty(world, i) {
        return vec![match world.spell(i) { Some(Spell::Jet) => Deed::Spell, Some(Spell::Frost) => Deed::Other, _ => Deed::Next }];
    }
    // 거울 앞에서 바로 얼릴 수도 있다.
    let grip = floor.crystal.lamps.iter().any(|l| light::within(l, p.pos));
    let frost = light::freezable(world, i).map(|_| match world.spell(i) {
        Some(Spell::Frost) => Deed::Spell,
        Some(Spell::Jet) => Deed::Other,
        _ => Deed::Next,
    });
    // 물의 그림이 앞에 붙으므로 원소를 바꾸는 버튼이 먼저다.
    if frost == Some(Deed::Next) {
        return frost.into_iter().chain(grip.then_some(Deed::Special)).collect();
    }
    if grip || frost.is_some() {
        return grip.then_some(Deed::Special).into_iter().chain(frost).collect();
    }
    // 상자는 드는 사람에게만 뜨고, 들고 있는 동안에는 던지는 버튼이다.
    if p.special == Special::Strength && world.level.crates.iter().any(|c| c.held || c.pos.distance(p.pos) < GRAB_RADIUS) {
        return vec![Deed::Special];
    }
    if world.can(Skill::Hook) && world.pick_hook(p.pos, p.facing).is_some() {
        return vec![Deed::Special];
    }
    // 아직 아무도 이긴 적이 없을 때만 쏘는 버튼을 알린다.
    let fresh = world.party.level == 1 && world.party.xp == 0;
    if fresh && world.level.enemies.iter().any(|e| e.alive && e.pos.distance(p.pos) < 10.0) {
        return vec![Deed::Attack];
    }
    vec![]
}

/// `wide`에 들게 줄인 글자의 크기.
pub(crate) fn within(ui: &Ui, text: &str, size: f32, wide: f32) -> f32 {
    size.min(wide / ui.width(text, 1.0))
}

/// 화면 아래에 뜨는 물건과 계약의 카드. `at`과 `size`는 그 사람의 화면이다. 버튼은 `good`일 때만 그린다.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut Ui, name: &str, about: &str, (key, call): (&str, &str), good: bool, at: Vec2, size: Vec2, k: f32) {
    // 긴 글은 줄이지 않고 두 줄로 쓴다.
    let long = ui.width(about, 18.0) > 424.0;
    let wide = Vec2::new(480.0, if long { 136.0 } else { 114.0 }) * k;
    let at = at + Vec2::new((size.x - wide.x) / 2.0, size.y - wide.y - 20.0 * k);
    ui.frame(Style::Slab, at, wide, k, Vec4::ONE);
    let used = headline(ui, name, at + Vec2::new(30.0, 24.0) * k, 24.0 * k, 1.0, Align::Left);
    ui.frame(Style::Rule, at + Vec2::new(20.0, 54.0) * k, Vec2::new(440.0, 10.0) * k, k, SEPIA);
    ui.wrapped(about, at + Vec2::new(28.0, 68.0) * k, 424.0 * k, 18.0 * k, rgba(QUILL, 1.0), usize::MAX);
    let call = (if good { key } else { "" }, call);
    prompts(ui, &[call], at + Vec2::new(450.0, 28.0) * k, 18.0 * k, 400.0 * k - used, rgba(if good { QUILL } else { RUST }, 1.0), Align::Right);
}

pub(crate) struct Buttons {
    pub jump: String,
    pub attack: String,
    pub special: String,
    pub dash: String,
    pub roll: String,
    pub swap: String,
    pub menu: String,
    pub sheet: String,
    pub spell: String,
    pub next: String,
    pub other: String,
}

pub(crate) fn buttons(device: Option<Device>, pad: &Binds) -> Buttons {
    let [jump, attack, special, dash, roll, swap, menu, spell, next, other] = match device {
        Some(Device::Pad(_)) => [Deed::Jump, Deed::Attack, Deed::Special, Deed::Dash, Deed::Roll, Deed::Swap, Deed::Menu, Deed::Spell, Deed::Next, Deed::Other].map(|d| pad.label(d)),
        Some(Device::Keyboard(1)) => ["Enter", ".", "/", ",", "오른쪽 Shift", ";", "Backspace", "'", "[", "\\"].map(str::to_owned),
        _ => ["Space", "F", "G", "E", "왼쪽 Shift", "Q", "Tab", "R", "T", "V"].map(str::to_owned),
    };
    let sheet = match device {
        Some(Device::Pad(_)) => "Select",
        Some(Device::Keyboard(1)) => "=",
        _ => "I",
    };
    Buttons { jump, attack, special, dash, roll, swap, menu, sheet: sheet.to_owned(), spell, next, other }
}

/// 밑에 줄을 그은, 종이에 쓰는 제목. `at`은 글자의 위쪽 가운데다.
pub(crate) fn title(ui: &mut Ui, text: &str, at: Vec2, size: f32, wide: f32, k: f32) {
    headline(ui, text, at, size, 1.0, Align::Center);
    ui.frame(Style::Rule, at + Vec2::new(-wide / 2.0, size * 1.35), Vec2::new(wide, 12.0 * k), k, SEPIA);
}

/// 말하는 이의 이름과 머그샷.
fn person(world: &World, worn: [Option<Element>; 2], who: Speaker, mood: usize) -> (&'static str, (usize, u32)) {
    match who {
        // 지하실에서 키 눈금을 본 뒤로 두 사람은 제 이름으로 불린다.
        Speaker::One => (if world.named() { NAMES[0] } else { "1P" }, face(world.place(), worn[0], 0, mood)),
        Speaker::Two => (if world.named() { NAMES[1] } else { "2P" }, face(world.place(), worn[1], 1, mood)),
        Speaker::Keeper => ("모리", (KEEPER + mood, 0xf0a878)),
        Speaker::Peddler(Place::Clock) => ("한결", (HANGYEOL + mood, 0xc8a45c)),
        Speaker::Peddler(Place::Crystal) => ("서리", (SEORI + mood, 0x8cc4e0)),
        Speaker::Peddler(Place::Heart) => ("그믐", (GEUMEUM + mood, 0xa884c8)),
        Speaker::Peddler(Place::Throne) => ("마루", (MARU + mood, 0xd08890)),
        Speaker::Peddler(_) => ("달래", (DALLAE + mood, 0x9cc07a)),
        Speaker::Shadow => ("???", (SHADOW + mood, 0x8f86c8)),
        Speaker::Princess => ("아리 공주", (PRINCESS + mood, 0xa8dcff)),
        Speaker::Seogi => ("서기", (SEOGI + mood, 0xc8a878)),
        Speaker::Gatekeeper => (if world.named() { "장여" } else { "문지기" }, (JANGYEO + mood, 0x9aa88c)),
        Speaker::Greng | Speaker::Boss(Place::Keep) => ("그렝이", (GRENG + mood, 0xb8a888)),
        Speaker::Byeotnwi | Speaker::Boss(Place::Steeple) => ("볕뉘", (BYEOTNWI + mood, 0xe8dcc0)),
        // 얼굴이 없는 목소리라 그림은 쓰지 않는다. 그 자리에는 `lamps`를 그린다.
        Speaker::Lamp => ("등", (LAMPS, 0xffb060)),
        Speaker::Boss(Place::Roof) => ("너새", (NEOSAE + mood, 0x5fa8a0)),
        Speaker::Boss(Place::Belfry) => ("당목", (DANGMOK + mood, 0xc08a4a)),
        Speaker::Boss(Place::Garden) => ("팔랑", (PALANG + mood, forms::color(Some(Element::Wind)))),
        Speaker::Boss(Place::Clock) => ("째깍", (JEKKAK + mood, forms::color(Some(Element::Fire)))),
        Speaker::Boss(Place::Crystal) => ("반짝", (GOLEM + mood, forms::color(Some(Element::Water)))),
        Speaker::Boss(Place::Throne) => ("무지개 공주 아리", (ARI + mood, 0xc9a4f0)),
        // 이기기 전에는 두건 속을 보여 주지 않는다.
        Speaker::Boss(_) if world.level.floor.as_ref().and_then(|f| f.boss.as_ref()).is_some_and(|b| b.kind == Place::Heart && b.hp > 0.0) => ("사락", (SHADOW + mood, 0x8f86c8)),
        Speaker::Boss(_) => ("꼬마 구름", (CLOUD + mood, 0x8fb4f0)),
    }
}

/// 놀이를 멈추지 않고 화면 밑에 잠깐 뜨는 외침. 이름은 그 사람의 빛깔이다.
fn shout(ui: &mut Ui, world: &World, worn: [Option<Element>; 2], k: f32) {
    let Some((line, age)) = world.call() else { return };
    let (name, (_, own)) = person(world, worn, line.who, line.mood as usize);
    let shown = (age as f32 / 10.0).min((sim::keep::tale::dwell(line).saturating_sub(age)) as f32 / 16.0).clamp(0.0, 1.0);
    let size = 26.0 * k;
    let (first, gap) = (ui.width(tr(name), size), 16.0 * k);
    let wide = first + gap + ui.width(tr(line.text), size);
    // 위아래로 나뉜 화면에서는 아래쪽 사람을 덮지 않게 그 화면의 위쪽에 띄운다.
    let low = if world.stacked() && !world.solo() && !world.one_screen { ui.size.y / 2.0 + 26.0 * k } else { ui.size.y - 118.0 * k };
    let at = Vec2::new((ui.size.x - wide) / 2.0, low);
    ui.rect(at - Vec2::new(24.0, 11.0) * k, Vec2::new(wide + 48.0 * k, size * 1.35 + 22.0 * k), rgba(0x15100c, 0.62 * shown), 0.0);
    ui.text(name, at, size, rgba(own, shown), Align::Left);
    ui.text(line.text, at + Vec2::X * (first + gap), size, rgba(0xf4ead6, shown), Align::Left);
}

/// 놀던 화면 위에 빈 상자가 먼저 뜨지 않게, 화면이 말하는 이에게 간 다음에 그린다.
fn talk(ui: &mut Ui, world: &World, worn: [Option<Element>; 2], devices: [Option<Device>; 2], pad: &Binds, k: f32) {
    let Some(talk) = world.talk.as_ref().filter(|t| t.wait == 0 && world.cinema(0.0).is_some()) else { return };
    let line = talk.line();
    let look = |mood: Mood| {
        let (name, (picture, own)) = person(world, worn, line.who, mood as usize);
        (name, (picture, tint(mood, own)))
    };
    let ((name, picture), (_, from)) = (look(line.mood), look(talk.before()));
    let turn = change(talk.age as f32 * DT).filter(|_| from.0 != picture.0).map(|c| (from, c));
    let size = Vec2::new(1060.0, 214.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, ui.size.y - size.y - 20.0 * k);
    ui.frame(Style::Slab, at, size, 1.2 * k, Vec4::ONE);
    // 머그샷은 상자보다 조금 크게 두어 튀어나와 보인다.
    portrait(ui, picture, turn, at + Vec2::new(36.0, -34.0) * k, 200.0 * k, 1.5 * k);
    if matches!((line.who, &world.players), (Speaker::One, [None, _]) | (Speaker::Two, [_, None])) {
        // 자리에 없는 짝은 제 얼굴이 아니라 허리의 등에 비친 그림자로 말한다.
        ui.rect(at + Vec2::new(36.0, -34.0) * k, Vec2::splat(200.0 * k), rgba(0x2a1c10, 0.55), 0.0);
    }
    let text = at + Vec2::new(270.0, 0.0) * k;
    let used = headline(ui, name, text + Vec2::new(0.0, 26.0) * k, 25.0 * k, 1.0, Align::Left);
    let line_at = text + Vec2::new(used + 16.0 * k, 41.0 * k);
    ui.rect(line_at, Vec2::new(at.x + size.x - 40.0 * k - line_at.x, k.max(1.0)), rgba(QUILL, 0.4), 0.0);
    // 글자를 쓰는 빠르기는 한국어로 세므로, 길이가 다른 언어도 같은 때에 끝난다.
    let shown = if talk.typed() { usize::MAX } else { talk.shown() * tr(line.text).chars().count() / line.text.chars().count() };
    ui.wrapped(line.text, text + Vec2::new(0.0, 65.0) * k, 750.0 * k, 28.0 * k, rgba(QUILL, 1.0), shown);
    if talk.typed() {
        let blink = 0.75 + 0.25 * (talk.ticks as f32 * 0.12).sin();
        let b = buttons(devices[usize::from(world.players[0].is_none())], pad);
        let right = at + Vec2::new(1022.0, 176.0) * k;
        if let Some(gave) = talk.offers() {
            // 등을 건네는 대사는 저마다 제 단추를 누른다. 먼저 누른 사람은 내민 채로 기다린다.
            let mut left = right.x;
            for i in (0..2).rev().filter(|&i| world.players[i].is_some()) {
                let own = buttons(devices[i], pad);
                let row: (&str, &str) = if gave[i] { ("", "등을 내밀었다") } else { (&own.jump, "등을 내민다") };
                let spot = Vec2::new(left, right.y);
                prompts(ui, &[row], spot, 16.0 * k, 300.0 * k, rgba(DYES[i], if gave[i] { 1.0 } else { blink }), Align::Right);
                left -= 250.0 * k;
            }
        } else if matches!(talk.scene, sim::story::Scene::Cellar(_) | sim::story::Scene::Supper) {
            // 지하실의 토막과 밥상의 밤은 건너뛰지 못한다.
            prompts(ui, &[(&b.jump, "다음")], right, 16.0 * k, 700.0 * k, rgba(FADED, blink), Align::Right);
        } else {
            prompts(ui, &[(&b.jump, "다음"), (&b.dash, "건너뛰기")], right, 16.0 * k, 700.0 * k, rgba(FADED, blink), Align::Right);
        }
    }
}

fn menu(ui: &mut Ui, world: &World, devices: [Option<Device>; 2], settings: &Settings, k: f32) {
    let Some(rows) = world.menu else { return };
    let pad = &settings.pad;
    // 줄이 늘어도 아래의 설명을 가리지 않는다. 능력치 창의 위에는 경험치가 있다.
    let (top, step) = if world.sheet { (200.0, 116.0) } else { (142.0, 414.0 / world.rows().len() as f32) };
    ui.frame(Style::Gloom, Vec2::ZERO, ui.size, k, Vec4::ONE.with_w(0.8));
    let players: Vec<usize> = (0..2).filter(|&i| world.players[i].is_some()).collect();
    let size = Vec2::new(540.0, 640.0) * k;
    let gap = 24.0 * k;
    let left = (ui.size.x - size.x * players.len() as f32 - gap * (players.len() - 1) as f32) / 2.0;
    for (n, &i) in players.iter().enumerate() {
        let hero = &world.heroes[i];
        let at = Vec2::new(left + (size.x + gap) * n as f32, (ui.size.y - size.y) / 2.0);
        ui.frame(Style::Slab, at, size, 1.2 * k, Vec4::ONE);
        portrait(ui, face(world.place(), world.worn(i), i, if hero.points > 0 { Mood::Happy } else { Mood::Calm } as usize), None, at + Vec2::new(42.0, 36.0) * k, 80.0 * k, k);
        let b = buttons(devices[i], pad);
        let bagged = world.bag[i].filter(|_| world.sheet);
        if world.sheet {
            headline(ui, &fill("{0}P  레벨 {1}", &[&(i + 1), &world.party.level]), at + Vec2::new(144.0, 30.0) * k, 28.0 * k, 1.0, Align::Left);
            ui.text(&fill("성장 점수 {0}", &[&hero.points]), at + Vec2::new(144.0, 66.0) * k, 19.0 * k, rgba(if hero.points > 0 { RUST } else { FADED }, 1.0), Align::Left);
            // 두 장의 이름. 보고 있는 장에는 붉은 줄을 긋는다.
            let mut x = 144.0 * k + ui.key(&b.swap, at + Vec2::new(144.0, 100.0) * k, 15.0 * k, 1.0) + 14.0 * k;
            for (name, open) in [("능력치", bagged.is_none()), ("가방", bagged.is_some())] {
                let spot = at + Vec2::new(x, 97.0 * k);
                let wide = ui.width(name, 19.0 * k);
                if open {
                    ui.frame(Style::Chosen, spot + Vec2::new(-3.0, 25.0) * k, Vec2::new(wide + 12.0 * k, 5.0 * k), k, Vec4::ONE);
                }
                ui.text(name, spot, 19.0 * k, rgba(if open { QUILL } else { FADED }, if open { 1.0 } else { 0.8 }), Align::Left);
                x += wide + 26.0 * k;
            }
        } else {
            headline(ui, &fill("{0}P  메뉴", &[&(i + 1)]), at + Vec2::new(144.0, 40.0) * k, 28.0 * k, 1.0, Align::Left);
            prompts(ui, &[(&b.sheet, ""), (&b.swap, "능력치와 가방")], at + Vec2::new(144.0, 86.0) * k, 17.0 * k, 350.0 * k, rgba(FADED, 1.0), Align::Left);
        }
        let middle = at + Vec2::new(270.0, 591.0) * k;
        if devices[i].is_none() {
            let lost = "연결이 끊겼다. 패드 A나 키보드 점프를 누르면 이어서 한다";
            ui.text(lost, middle, within(ui, lost, 16.0 * k, 480.0 * k), rgba(QUILL, 1.0), Align::Center);
        } else {
            let leave = if matches!(devices[i], Some(Device::Pad(_))) { "Select" } else { "Delete" };
            let press = if bagged.is_some() { "들기" } else if world.sheet { "올리기" } else { "누르기" };
            let help = [("위아래", "고르기"), (&b.jump, press), (if world.sheet { &b.sheet } else { &b.menu }, "닫기"), (leave, "나가기")];
            // 가방에서는 네 쪽으로 움직이고, 나가는 것은 2P가 메뉴에서만 할 수 있다.
            prompts(ui, &help[usize::from(bagged.is_some())..if i == 0 || world.sheet { 3 } else { 4 }], middle, 15.0 * k, 470.0 * k, rgba(FADED, 1.0), Align::Center);
        }
        if let Some(cell) = bagged {
            bag(ui, world, i, cell, at + Vec2::new(36.0, 146.0) * k, k);
            continue;
        }
        if world.sheet {
            let (xp, goal) = (world.party.xp, world.party.goal());
            ui.text(&fill("경험치 {0} / {1}", &[&xp, &goal]), at + Vec2::new(44.0, 146.0) * k, 17.0 * k, rgba(QUILL, 1.0), Align::Left);
            ui.gauge(at + Vec2::new(42.0, 172.0) * k, Vec2::new(456.0, 12.0) * k, xp as f32 / goal as f32, rgba(0xa8812f, 1.0), k * 0.7);
        }
        for (n, &choice) in world.rows().iter().enumerate() {
            let at = at + Vec2::new(36.0, top + n as f32 * step) * k;
            let (icon, name, value) = row(world, settings, i, choice);
            let idle = choice == Choice::Home && !world.can_go_home();
            let chosen = rows[i] == n;
            let ink = rgba(if chosen { BONE } else { QUILL }, if idle { 0.4 } else { 1.0 });
            ui.frame(if chosen { Style::Chosen } else { Style::Row }, at, Vec2::new(468.0, step - 4.0) * k, k, Vec4::ONE);
            if let Choice::Stat(stat) = choice {
                // 능력치는 지금의 값까지 두 줄로 적는다.
                let now = match stat {
                    Stat::Power => fill("공격의 세기 {0}", &[&format!("{:.1}", hero.damage())]),
                    Stat::Vigor => fill("체력 {0} / {1}", &[&hero.hp.ceil(), &hero.max_hp()]),
                    Stat::Breath => fill("공격 간격 {0}초", &[&format!("{:.2}", hero.cooldown() as f32 * DT)]),
                };
                ui.icon(icon, at + Vec2::new(22.0, 28.0) * k, 56.0 * k, Vec4::ONE);
                ui.text(name, at + Vec2::new(98.0, 26.0) * k, 25.0 * k, ink, Align::Left);
                ui.text(&now, at + Vec2::new(98.0, 62.0) * k, 18.0 * k, ink, Align::Left);
                ui.text(&value, at + Vec2::new(444.0, 38.0) * k, 30.0 * k, ink, Align::Right);
                continue;
            }
            ui.icon(icon, at + Vec2::new(18.0, (step - 32.0) / 2.0) * k, 28.0 * k, Vec4::ONE.with_w(ink.w));
            ui.text(name, at + Vec2::new(58.0, (step - 21.0) / 2.0) * k, 20.0 * k, ink, Align::Left);
            ui.text(&value, at + Vec2::new(450.0, (step - 21.0) / 2.0) * k, 20.0 * k, ink, Align::Right);
        }
        // 고른 줄의 설명만 보여 주어 글이 많아 보이지 않게 한다.
        let about = match world.rows()[rows[i]] {
            Choice::Home if world.place() == Place::Well => "이미 우물 마당에 있다",
            Choice::Home if world.place() == Place::Summit && !world.can_go_home() => "등을 끈 뒤로는 안의 계단뿐이다",
            Choice::Home if !world.can_go_home() => "안뜰에 가 본 뒤부터 쓸 수 있다",
            Choice::Home if matches!(world.place(), Place::Roof | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit) && !world.sure[i] => "층을 그만두고 우물 마당의 문 앞으로 돌아간다",
            Choice::Home if world.place() == Place::Rooms && world.sure[i] => "한 번 더 누르면 정원으로 돌아간다",
            Choice::Home if world.place() == Place::Garden && world.sure[i] => "한 번 더 누르면 돌아간다. 정원과 새 방에서 한 일은 사라진다",
            Choice::Home if world.sure[i] => "한 번 더 누르면 돌아간다. 이 층에서 한 일은 사라진다",
            Choice::Quit if world.sure[i] => "한 번 더 누르면 저장하고 끝낸다",
            Choice::Stat(stat) => STATS[stat as usize].2,
            Choice::Drain => "끄면 느긋하게 둘러볼 수 있다 (둘 다 적용)",
            Choice::Music | Choice::Effects => "왼쪽과 오른쪽으로 조절한다",
            Choice::Screen => "창과 전체 화면을 바꾼다",
            Choice::Pads => "키와 버튼을 보고, 컨트롤러의 버튼을 바꾼다",
            Choice::Calm => "시점을 바꾸지 않고 되도록 뒤에서 따라간다",
            Choice::Home if world.place() == Place::Rooms => "정원으로 나간다. 안뜰로 가기 전에는 이어서 할 수 있다",
            Choice::Home => "층을 그만두고 다른 층을 고른다",
            Choice::Quit => "지금까지 한 일을 저장하고 끝낸다",
        };
        ui.text(about, at + Vec2::new(270.0, 562.0) * k, within(ui, about, 17.0 * k, 480.0 * k), rgba(RUST, 1.0), Align::Center);
    }
}

/// 가진 물건을 펴 보인다. 빈 칸은 비워 두고, 고른 칸의 물건만 이름과 하는 일을 적는다. `at`은 왼쪽 위다.
fn bag(ui: &mut Ui, world: &World, i: usize, chosen: usize, at: Vec2, k: f32) {
    const SIDE: f32 = 96.0;
    let party = &world.party;
    let owned = |cell: usize| BAG.get(cell).is_none_or(|&w| party.has(w));
    let held = |cell: usize| BAG.get(cell) == Some(&Ware::Weapon(world.heroes[i].weapon));
    for cell in 0..BAG_CELLS {
        let corner = at + Vec2::new((cell % BAG_WIDE) as f32 * (468.0 - SIDE) / (BAG_WIDE - 1) as f32, (cell / BAG_WIDE) as f32 * 102.0) * k;
        let middle = corner + SIDE / 2.0 * k;
        ui.frame(Style::Cell, corner, Vec2::splat(SIDE * k), k, Vec4::ONE);
        if cell == chosen {
            ui.frame(Style::Chosen, corner + 9.0 * k, Vec2::splat((SIDE - 18.0) * k), k, Vec4::ONE);
        }
        if !owned(cell) {
            continue;
        }
        let icon = match BAG.get(cell) {
            Some(Ware::Weapon(w)) => arm(i, *w),
            Some(Ware::Lens) => Icon::Lens,
            Some(Ware::Boots) => Icon::Boots,
            Some(_) => Icon::Basket,
            None => Icon::Coin,
        };
        ui.icon(icon, middle - 30.0 * k, 60.0 * k, Vec4::ONE);
        if held(cell) {
            ui.cursor(middle, 106.0 * k, k, Vec4::ONE);
        }
        if BAG.get(cell).is_none() {
            let count = party.purse.to_string();
            let wide = ui.width(&count, 17.0 * k) + 14.0 * k;
            let tag = corner + Vec2::splat(SIDE * k) - Vec2::new(wide + 5.0 * k, 28.0 * k);
            ui.panel(tag, Vec2::new(wide, 23.0 * k), rgba(0xd9c594, 1.0), rgba(QUILL, 1.0), 1.2 * k, 2.0 * k);
            ui.text(&count, tag + Vec2::new(wide / 2.0, 1.0 * k), 17.0 * k, rgba(QUILL, 1.0), Align::Center);
        }
    }
    let (name, about) = match BAG.get(chosen) {
        _ if !owned(chosen) => ("빈 칸", "아직 찾지 못했다"),
        Some(&Ware::Weapon(w)) => (WEAPONS[w].names[i], WEAPONS[w].about),
        Some(&w) => ware(w, world.place().remade()),
        None => ("동전 주머니", "성에서 주운 동전. 상점에서 물건을 산다"),
    };
    let line = at + Vec2::new(8.0, 326.0) * k;
    headline(ui, name, line, 23.0 * k, 1.0, Align::Left);
    if held(chosen) {
        ui.text("들고 있다", line + Vec2::new(452.0, 4.0) * k, 17.0 * k, rgba(RUST, 1.0), Align::Right);
    }
    ui.frame(Style::Rule, line + Vec2::new(-8.0, 32.0) * k, Vec2::new(468.0, 10.0) * k, k, SEPIA);
    ui.wrapped(about, line + Vec2::Y * 48.0 * k, 452.0 * k, 18.0 * k, rgba(QUILL, 1.0), usize::MAX);
}

fn on(on: bool) -> String {
    if on { "켬" } else { "끔" }.to_owned()
}

fn row(world: &World, settings: &Settings, i: usize, choice: Choice) -> (Icon, &'static str, String) {
    match choice {
        Choice::Stat(stat) => {
            let icon = [Icon::Power, Icon::Vigor, Icon::Breath][stat as usize];
            (icon, STATS[stat as usize].1, format!("+{}", world.heroes[i].stat(stat)))
        }
        Choice::Drain => (Icon::Clock, "체력이 저절로 줄기", on(world.drain)),
        Choice::Home => (Icon::Home, if world.place().remade() { "우물 마당으로 돌아가기" } else if world.place() == Place::Rooms && !world.trial() { "정원으로 돌아가기" } else { "안뜰로 돌아가기" }, String::new()),
        Choice::Pads => (Icon::Gear, "조작", String::new()),
        Choice::Quit => (Icon::Exit, "저장하고 끝내기", String::new()),
        _ => setting(settings, choice),
    }
}

/// 시작 화면과 게임 안의 메뉴가 함께 쓰는 설정의 줄.
pub(crate) fn setting(settings: &Settings, choice: Choice) -> (Icon, &'static str, String) {
    let level = |v: i32| if v == 0 { "끔".to_owned() } else { format!("{v} / {STEPS}") };
    match choice {
        Choice::Music => (Icon::Sound, "음악", level(settings.music)),
        Choice::Effects => (Icon::Horn, "효과음", level(settings.effects)),
        Choice::Screen => (Icon::Screen, "전체 화면", on(settings.full)),
        Choice::Calm => (Icon::Eye, "흔들림이 적은 화면", on(settings.calm)),
        _ => unreachable!("설정이 아닌 줄: {choice:?}"),
    }
}

/// 마지막 층을 깬 뒤 올라가는 이름들.
fn credits(ui: &mut Ui, world: &World, seconds: f32, k: f32) {
    // 화면은 어두운 색끼리 섞이지 않아, 비치는 정도가 숫자보다 크다.
    ui.rect(Vec2::ZERO, ui.size, rgba(0x050308, (seconds * 0.36).min(0.9)), 0.0);
    let middle = ui.size.x / 2.0;
    let time = fill("걸린 시간 {0}   레벨 {1}   기절 {2}번", &[&clock(world.tick - (seconds / DT).round() as u32), &world.party.level, &world.faints]);
    let lines: [(&str, f32, u32); 14] = [
        (TITLE, 72.0, GOLD),
        ("성은 다시 하늘에 섰고, 모두가 돌아가며 밤노래를 이었다", 28.0, CREAM),
        (&time, 22.0, CREAM),
        ("", 40.0, CREAM),
        ("모형과 동작", 22.0, GOLD),
        ("LapaModels   Kilutica 3d   Quaternius", 24.0, CREAM),
        ("", 24.0, CREAM),
        ("글꼴", 22.0, GOLD),
        ("Hahmlet   Yeon Sung   Grenze Gotisch", 24.0, CREAM),
        ("", 24.0, CREAM),
        ("그리고", 22.0, GOLD),
        ("끝까지 올라와 준 그대에게", 24.0, CREAM),
        ("", 60.0, CREAM),
        ("이제 그대는 쉬어라. 남은 밤은 우리가 지키마.", 40.0, GOLD),
    ];
    let mut y = ui.size.y - seconds * 58.0 * k;
    for (text, size, color) in lines {
        if (-size * k..ui.size.y).contains(&y) && !text.is_empty() {
            // 작은 금박은 밝은 배경에서 흐려진다.
            if color == GOLD && size >= 40.0 {
                gilded(ui, text, Vec2::new(middle, y), size * k, 1.0, Align::Center);
            } else {
                outlined(ui, text, Vec2::new(middle, y), size * k, rgba(color, 1.0), Align::Center);
            }
        }
        y += (size + 20.0) * k;
    }
}

/// 시작과 완주를 알린다.
fn banner(ui: &mut Ui, world: &World, players: &[usize], devices: [Option<Device>; 2], k: f32) {
    let middle = ui.size.x / 2.0;
    let text = match world.finished {
        // 지붕길의 끝에서 뛰노는 사람을 오래 가리지 않는다.
        Some(tick) if world.place() == Place::Roof && world.since(tick) > 2.5 => return,
        Some(tick) => fill("완주! {0}초", &[&format!("{:.1}", tick as f32 * DT)]),
        None => {
            // 둘째 사람이 들어올 버튼을 처음 잠깐 보여 준다.
            if players.len() == 1 && world.tick < 600 {
                // 비어 있는 쪽에 띄운다.
                let (x, align) = if players[0] == 0 { (ui.size.x - 16.0 * k, Align::Right) } else { (16.0 * k, Align::Left) };
                let at = Vec2::new(x, 16.0 * k);
                let key = if devices[0] == Some(Device::Keyboard(1)) { "Space" } else { "Enter" };
                prompts(ui, &[("", "2P"), (key, ""), ("패드 A", "")], at + Vec2::Y * 4.0 * k, 17.0 * k, ui.size.x, rgba(CREAM, 1.0), align);
            }
            return;
        }
    };
    // 같은 때에 뜨는 새 능력의 이름을 가리지 않게 아래쪽에 둔다.
    let size = Vec2::new(620.0, 138.0) * k;
    // 지붕길의 끝은 발밑의 사람을 가리므로 하늘 쪽에 건다.
    let y = if world.place() == Place::Roof { 160.0 * k } else { ui.size.y - size.y - 84.0 * k };
    let at = Vec2::new(middle - size.x / 2.0, y);
    ui.frame(Style::Slab, at, size, k, Vec4::ONE);
    title(ui, &text, Vec2::new(middle, at.y + if world.place() == Place::Roof { 40.0 } else { 26.0 } * k), 48.0 * k, 520.0 * k, k);
    // 층이 없는 시험 코스는 스스로 넘어가지 않는다.
    if world.level.floor.is_none() {
        prompts(ui, &[("R", ""), ("Start", "")], Vec2::new(middle, at.y + 102.0 * k), 18.0 * k, ui.size.x, rgba(QUILL, 1.0), Align::Center);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 잇따라 맞히거나 둘이 한 틱에 맞혀도 두 자리 수가 서로 덮지 않는다.
    #[test]
    fn quick_numbers_sit_apart() {
        for (a, b) in [((100, 0), (100, 1)), ((100, 0), (105, 0)), ((100, 0), (110, 0)), ((100, 1), (112, 0))] {
            let gap = (seat(a.0, a.1) - seat(b.0, b.1)).abs();
            assert!(gap.x >= 1.2 || gap.y >= 1.0, "{a:?} {b:?}");
        }
    }

    #[test]
    fn a_face_turns_brow_first_and_never_jumps() {
        let frames: Vec<Change> = (0..200).map_while(|n| change(n as f32 / 120.0)).collect();
        let (first, last) = (frames[0], frames[frames.len() - 1]);
        assert!(first.parts == [0.0; 3] && last.parts.iter().all(|&p| p > 0.99));
        assert!([first, last].iter().all(|c| c.blink < 0.01 && c.nod < 0.001 && c.tilt < 0.001));
        assert!(frames.iter().all(|c| c.parts.is_sorted_by(|a, b| a >= b) && c.blink <= 0.8));
        assert!(frames.iter().any(|c| c.blink > 0.75));
        for pair in frames.windows(2) {
            assert!((0..3).all(|i| (0.0..0.05).contains(&(pair[1].parts[i] - pair[0].parts[i]))));
        }
    }

    #[test]
    fn every_worn_element_has_its_own_picture() {
        let mut seen = std::collections::HashSet::new();
        for i in 0..2 {
            for weapon in [0, sim::rpg::BOULDER, sim::rpg::GUST, sim::rpg::FLAME, sim::rpg::TIDE] {
                (0..=HURT).for_each(|mood| assert!(seen.insert(face(Place::Garden, WEAPONS[weapon].bubble.element, i, mood).0)));
            }
        }
        assert_eq!((seen.len(), seen.iter().max(), pictures().len()), (CAT, Some(&(CAT - 1)), BYEOTNWI + MOODS));
        for png in pictures() {
            assert_eq!(image::load_from_memory(png).unwrap().into_rgba8().dimensions(), (384, 384));
        }
    }

    /// 새 1층의 모든 대사는 혼자든 둘이든 말하는 사람의 새 얼굴로 나온다.
    #[test]
    fn every_line_on_the_new_floor_has_a_new_face() {
        use sim::story::{Scene, Talk};
        let mut world = World::new(sim::level::Level::of(Place::Roof));
        for players in [&[0][..], &[1], &[0, 1]] {
            world.players = [None, None];
            players.iter().for_each(|&i| world.join(i));
            for scene in [Scene::Enter(Place::Roof), Scene::Boss(Place::Roof), Scene::Won(Place::Roof)].into_iter().chain((0..4).map(|n| Scene::Sight(Place::Roof, n))) {
                let mut talk = Talk::new(scene, world.solo());
                loop {
                    let (name, (picture, _)) = person(&world, [None; 2], talk.line().who, talk.line().mood as usize);
                    let own = match name { "1P" => ONE_NEW, "2P" => TWO_NEW, "너새" => NEOSAE, "서기" => SEOGI, _ => panic!("{scene:?} {name}") };
                    assert_eq!(picture, own + talk.line().mood as usize, "{scene:?}");
                    if !talk.advance() {
                        break;
                    }
                }
            }
        }
        assert_eq!(person(&world, [None; 2], Speaker::Gatekeeper, 0), ("문지기", (JANGYEO, 0x9aa88c)));
    }

    /// 능력마다 누를 버튼이 있고, 잠긴 문은 모자란 원소만 보여 준다.
    #[test]
    fn locks_and_lessons_need_no_words() {
        let b = buttons(None, &Binds::default());
        for skill in [Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound, Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire] {
            assert!(button(skill, 0, &b).is_some() && (button(skill, 1, &b).is_none() == (skill == Skill::Pound)), "{skill:?}");
        }
        assert!(ELEMENTS.into_iter().all(|e| need(e.skill()).is_some()) && need(Skill::Dash).is_none());
        let mut party = Party::default();
        assert_eq!(missing(Place::Belfry, &party), [Mark::Lock]);
        assert_eq!(missing(Place::Heart, &party).len(), 4);
        party.cleared.push(Place::Clock);
        let marks = missing(Place::Heart, &party);
        assert!(marks.len() == 3 && !marks.contains(&Mark::Sheet(Icon::Fire)) && marks[0] == Mark::Lock);
        assert_eq!(missing(Place::Throne, &party), [Mark::Lock]);
    }

    /// `who`가 `p`에 내려선 세상. 고리와 대시와 물을 알고 물을 들었다.
    fn stand(place: Place, who: &[usize], p: Vec3) -> World {
        let mut w = World::new(sim::level::Level::of(place));
        w.party.skills = vec![Skill::Hook, Skill::Dash, Skill::Water];
        for &i in who {
            w.join(i);
            w.heroes[i].element = Element::Water;
            w.players[i].as_mut().unwrap().pos = p + Vec3::Y * sim::RADIUS;
        }
        (0..20).for_each(|_| w.step([sim::Input::IDLE; 2]));
        w
    }

    /// 종탑의 고리와 긁개, 유리홀의 거울 앞에서는 제 버튼만 뜬다.
    #[test]
    fn every_device_shows_its_button() {
        use sim::belfry::{DRUM, drum, porch, spot};
        for i in 0..2 {
            let ring = sim::belfry::AXIS[sim::belfry::PORCH] + porch::RING;
            assert_eq!(handy(&stand(Place::Belfry, &[i], ring + Vec3::new(-13.5, -porch::RING.y, 5.5)), i), [Deed::Special]);
            let comb = |a: f32| stand(Place::Belfry, &[i], spot(DRUM, 10.4, a, drum::height(0)));
            let barred: Vec<World> = (0..36).map(|n| comb(n as f32 * 10.0)).filter(|w| drum::calls(w, i)).collect();
            assert!(!barred.is_empty() && barred.iter().all(|w| handy(w, i) == [Deed::Spell]), "{i} {}", barred.len());
        }
        let level = sim::level::Level::of(Place::Glass);
        for lamp in level.floor.as_ref().unwrap().crystal.lamps.iter().filter(|l| !l.fixed() && l.ride.is_none()) {
            for i in 0..2 {
                let grips = |way: Vec3| handy(&stand(Place::Glass, &[i], lamp.foot + way * 1.4), i).starts_with(&[Deed::Special]);
                assert!([Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].into_iter().any(grips), "{} {i}", lamp.foot);
            }
        }
    }

    /// 옛 태엽 탑의 태엽과 고리, 온실의 상자 앞에서는 제 버튼만 뜬다. 혼자면 1P의 태엽도 제 버튼으로 감는다.
    #[test]
    fn the_old_devices_show_their_buttons() {
        use sim::clock::{BELFRY, BELT, DIAL, HALL, ORGEL, PENDULUM, SHAFT, SPANS, YARD};
        let at = |room: usize, x: f32, y: f32| Vec3::new(SPANS[room][0] + x, y, 0.0);
        // 사람마다 제 태엽이 있는 자리
        let keys = [(YARD, [(18.4, 0.0), (33.6, 3.75)]), (HALL, [(4.0, 0.0), (32.25, 0.0)]), (HALL, [(50.0, 0.0), (14.0, 0.0)]), (DIAL, [(4.8, 0.0), (43.2, 0.0)]), (PENDULUM, [(90.8, 0.0), (95.2, 0.0)])];
        let both = [(SHAFT, 26.5, 0.3), (SHAFT, 11.5, sim::clock::well::TOP), (ORGEL, 6.0, 1.2), (BELT, 14.0, 0.0), (BELFRY, 15.0, 0.0)];
        for (room, spots) in keys.into_iter().chain(both.map(|(room, x, y)| (room, [(x, y); 2]))) {
            for i in 0..2 {
                let (x, y) = spots[i];
                let duo = stand(Place::Clock, &[0, 1], at(room, x, y));
                assert!(handy(&duo, i).contains(&Deed::Spell) && !handy(&duo, i).contains(&Deed::Other), "{room} {i} {:?}", handy(&duo, i));
                let (x, y) = spots[0];
                let solo = stand(Place::Clock, &[i], at(room, x, y));
                // 시계판의 바닥에서는 쥐면 바늘이 멎으니, 혼자면 뜨지 않는다.
                let deeds: &[Deed] = if room == DIAL { &[] } else { &[Deed::Spell] };
                assert_eq!(handy(&solo, i), deeds, "{room} {i}");
            }
        }
        // 추의 방의 첫 고리와 온실 앞뜰의 상자
        for i in 0..2 {
            assert_eq!(handy(&stand(Place::Clock, &[i], at(PENDULUM, 67.0, 0.0)), i), [Deed::Special]);
        }
        let level = sim::level::Level::of(Place::Crystal);
        assert_eq!(handy(&stand(Place::Crystal, &[0], level.crates[0].pos - Vec3::new(1.5, 0.6, 0.0)), 0), [Deed::Special]);
    }

    /// 우물을 푸는 동안, 다 오른 접시에서는 태엽 대신 고리가, 꼭대기의 종 앞에서는 태엽이 뜬다.
    #[test]
    fn the_wells_top_shows_the_hook_then_the_springs() {
        use sim::clock::{SHAFT, SPANS, well};
        for who in [&[0, 1][..], &[0], &[1]] {
            let mut w = World::new(sim::level::Level::of(Place::Clock));
            assert!(w.start_in(SHAFT));
            who.iter().for_each(|&i| w.join(i));
            let (mut hook, mut bell) = ([false; 2], [false; 2]);
            for _ in 0..90 * 60 {
                w.step(std::array::from_fn(|i| if who.contains(&i) { w.bot(i) } else { sim::Input::IDLE }));
                if w.players.iter().flatten().any(|p| p.pos.x > SPANS[SHAFT][1]) || w.level.group_on(well::CHIME, w.tick) {
                    break;
                }
                let atop = w.players.iter().flatten().all(|p| p.pos.y > well::TOP - 0.5);
                for &i in who {
                    let deeds = handy(&w, i);
                    // 둘이면 짝의 접시가, 혼자면 제 접시가 다 올랐을 때다.
                    if (0..2).any(|n| w.aboard(n, i) && w.pans()[if w.solo() { n } else { 1 - n }] == well::REST + well::TRAVEL) {
                        assert!(!deeds.contains(&Deed::Spell), "{who:?} {i} {deeds:?}");
                        hook[i] |= deeds == [Deed::Special];
                    }
                    bell[i] |= atop && deeds.contains(&Deed::Spell);
                    assert!(!deeds.contains(&Deed::Other), "{who:?} {i} {deeds:?}");
                }
            }
            // 둘이면 먼저 오른 쪽은 접시가 멎자마자 고리를 건다.
            assert!(hook.contains(&true) && who.iter().all(|&i| bell[i]), "{who:?} {hook:?} {bell:?}");
        }
    }

    /// 유리홀에서는 다른 원소를 들고 와도 물이 나가므로, 얼릴 빛 앞에서 바꾸라고 하지 않고 바로 얼리는 버튼이 뜬다. 둘이면 2P의 일이다.
    #[test]
    fn a_beam_in_the_glass_hall_freezes_at_once() {
        let level = sim::level::Level::of(Place::Glass);
        let floor = level.floor.as_ref().unwrap();
        // 폭포의 첫 창에서 내려오는 빛
        let foot = floor.crystal.lamps.iter().map(|l| l.foot).find(|&p| floor.room(p) == sim::glass::CASCADE).unwrap();
        for (who, i, blow) in [(&[0, 1][..], 1, Deed::Spell), (&[0], 0, Deed::Other), (&[1], 1, Deed::Spell)] {
            let mut w = stand(Place::Glass, who, foot + Vec3::NEG_Z * 1.4);
            for element in [Element::Water, Element::Wind] {
                w.heroes[i].element = element;
                assert_eq!(handy(&w, i), [blow], "{who:?} {element:?}");
            }
            assert!(who.len() == 1 || handy(&w, 0).is_empty(), "{:?}", handy(&w, 0));
            w.party.skills.pop();
            assert!(handy(&w, i).is_empty(), "{who:?}");
        }
    }

    /// 얼릴 빛 앞에서 다른 원소를 들었으면 바꾸는 버튼이, 물을 들면 얼리는 버튼이 뜬다. 둘이면 2P의 일이다.
    #[test]
    fn a_beam_asks_for_water_first() {
        for (who, i, blow) in [(&[0, 1][..], 1, Deed::Spell), (&[0], 0, Deed::Other), (&[1], 1, Deed::Spell)] {
            let mut w = World::new(sim::level::Level::of(Place::Crystal));
            w.party.skills = vec![Skill::Wind, Skill::Water];
            for &n in who {
                w.join(n);
                w.heroes[n].element = Element::Wind;
                w.players[n].as_mut().unwrap().pos = Vec3::new(6.5, sim::RADIUS, -1.0 - n as f32);
            }
            (0..20).for_each(|_| w.step([sim::Input::IDLE; 2]));
            assert_eq!(handy(&w, i).first(), Some(&Deed::Next), "{who:?}");
            assert!(who.len() == 1 || !handy(&w, 0).contains(&Deed::Next));
            w.heroes[i].element = Element::Water;
            assert!(handy(&w, i).contains(&blow) && !handy(&w, i).contains(&Deed::Next), "{who:?} {:?}", handy(&w, i));
            w.heroes[i].element = Element::Wind;
            w.party.skills.pop();
            assert!(!handy(&w, i).contains(&Deed::Next));
        }
    }

    /// 두루마리는 말린 채 나타나 다 풀리고, 다시 말려 사라진다. 어느 틱에도 튀지 않는다.
    #[test]
    fn a_scroll_unrolls_and_folds() {
        let all: Vec<_> = (0..=200).map(|n| unrolled(n as f32, 200.0 - n as f32)).collect();
        assert!(all[0] == (0.0, 0.0) && all[200].1 == 0.0 && all[200].0 < 0.01);
        assert!(all[60..150].iter().all(|a| (a.0 - 1.0).abs() < 0.01 && a.1 == 1.0));
        assert!(all.windows(2).all(|w| (w[1].0 - w[0].0).abs() < 0.2));
    }

    /// 표가 화면의 가장자리를 넘을 때 뾰족한 쪽이 튀지 않는다.
    #[test]
    fn a_marker_turns_without_a_jump() {
        let room = (Vec2::new(50.0, 200.0), Vec2::new(590.0, 640.0));
        let middle = (room.0 + room.1) / 2.0;
        for edge in [Vec2::new(50.0, 420.0), Vec2::new(590.0, 300.0), Vec2::new(320.0, 200.0), Vec2::new(320.0, 640.0)] {
            let away = edge - middle;
            let outside = settle(edge, Some(away.y.atan2(away.x)), room, 1.0);
            let inside = settle(edge - away * 0.004, None, room, 1.0);
            assert!((outside.0 - inside.0).abs() < 0.05 && (Vec2::from_angle(outside.1) - Vec2::from_angle(inside.1)).length() < 0.1, "{edge}");
            assert!((settle(middle, None, room, 1.0).1.sin() - 1.0).abs() < 1e-3);
        }
    }

    /// 표는 화면 안에 있으면 그 자리에, 밖이면 가장자리에서 그 사람이 있는 쪽을 가리킨다.
    #[test]
    fn beacon_points_to_the_partner() {
        let pose = Pose::new(Vec3::new(0.0, 2.0, 8.0), Vec3::Y);
        let (rect, room) = ((Vec2::ZERO, Vec2::new(640.0, 720.0)), (Vec2::new(50.0, 150.0), Vec2::new(590.0, 640.0)));
        let see = |p| beacon(pose, rect, p, room);
        assert_eq!(see(Vec3::Y).1, None);
        for (at, way) in [(Vec3::new(60.0, 1.0, 0.0), Vec2::X), (Vec3::new(-60.0, 1.0, 0.0), Vec2::NEG_X), (Vec3::new(0.0, 60.0, -5.0), Vec2::NEG_Y), (Vec3::new(0.0, 0.0, 60.0), Vec2::Y), (Vec3::new(50.0, 2.0, 20.0), Vec2::X)] {
            let (spot, out) = see(at);
            assert!(spot.cmpge(room.0 - 0.1).all() && spot.cmple(room.1 + 0.1).all(), "{at} {spot}");
            assert!(Vec2::from_angle(out.unwrap()).dot(way) > 0.8, "{at} {out:?}");
        }
    }
}
