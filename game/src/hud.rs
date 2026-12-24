//! 화면 위에 겹쳐 그리는 것: 체력, 지도, 대화, 메뉴.

use glam::{Vec2, Vec2Swizzles, Vec3, Vec4};
use sim::boss::Boss;
use sim::camera::Pose;
use sim::castle::{DEPTH, Floor, Place};
use sim::sign::Prize;
use sim::rpg::{Element, Event, Hero, STATS, Skill, WEAPONS, Ware};
use sim::story::{Mood, Speaker};
use sim::{Choice, DT, World};

use crate::{Device, door, forms, front, ring};
use crate::pads::{Binds, Deed};
use crate::render::{Rect, Split, view_rects, window_rect};
use crate::settings::{STEPS, Settings};
use crate::ui::{Align, Change, Icon, Skin, Ui, project, whole};

macro_rules! faces {
    ($($name:literal)*) => { [$(include_bytes!(concat!("../assets/portraits/", $name, ".png"))),*] };
}

/// 머그샷. 앞의 쉰 장은 사람마다 원소 다섯(없음, 흙, 바람, 불, 물)에 표정 다섯(`Mood` 넷과 아픔)이고,
/// 동물 둘 뒤로는 사람마다 `Mood` 넷이다.
pub const PICTURES: [&[u8]; 84] = faces!(
    "one" "one_happy" "one_sad" "one_angry" "one_hurt"
    "one_earth" "one_earth_happy" "one_earth_sad" "one_earth_angry" "one_earth_hurt"
    "one_wind" "one_wind_happy" "one_wind_sad" "one_wind_angry" "one_wind_hurt"
    "one_fire" "one_fire_happy" "one_fire_sad" "one_fire_angry" "one_fire_hurt"
    "one_water" "one_water_happy" "one_water_sad" "one_water_angry" "one_water_hurt"
    "two" "two_happy" "two_sad" "two_angry" "two_hurt"
    "two_earth" "two_earth_happy" "two_earth_sad" "two_earth_angry" "two_earth_hurt"
    "two_wind" "two_wind_happy" "two_wind_sad" "two_wind_angry" "two_wind_hurt"
    "two_fire" "two_fire_happy" "two_fire_sad" "two_fire_angry" "two_fire_hurt"
    "two_water" "two_water_happy" "two_water_sad" "two_water_angry" "two_water_hurt"
    "cat" "bird"
    "shadow" "shadow_happy" "shadow_sad" "shadow_angry"
    "princess" "princess_happy" "princess_sad" "princess_angry"
    "keeper" "keeper_happy" "keeper_sad" "keeper_angry"
    "palang" "palang_happy" "palang_sad" "palang_angry"
    "jekkak" "jekkak_happy" "jekkak_sad" "jekkak_angry"
    "golem" "golem_happy" "golem_sad" "golem_angry"
    "cloud" "cloud_happy" "cloud_sad" "cloud_angry"
    "ari" "ari_happy" "ari_sad" "ari_angry"
);
/// 크게 다친 얼굴. `Mood` 다음 번호다.
const HURT: usize = 4;
pub const CAT: usize = 50;
const SHADOW: usize = 52;
const PRINCESS: usize = 56;
const KEEPER: usize = 60;
const PALANG: usize = 64;
const JEKKAK: usize = 68;
const GOLEM: usize = 72;
const CLOUD: usize = 76;
/// 수정 왕관과 톱니바퀴 달린 보라 망토를 걸친 공주. 눈의 자리는 `PRINCESS`와 같다.
const ARI: usize = 80;

// shortcut: 저장 폴더는 예전 이름 `wind-castle` 그대로다, 바꾸면 예전 기록을 옮겨야 한다
pub const TITLE: &str = "구름 위의 성";
/// 제목 밑에 함께 쓰는 영어 이름.
pub(crate) const SUBTITLE: &str = "Elemental Secret Castle";
pub(crate) const COLORS: [u32; 2] = [0xffb52e, 0x4fc3ff];
pub(crate) const INK: u32 = 0x2e1a10;
pub(crate) const CREAM: u32 = 0xfff8ea;
pub(crate) const GOLD: u32 = 0xffc928;
/// 양피지 위에서 눈에 띄는 글자.
pub(crate) const RUST: u32 = 0x8f3a10;
pub(crate) const RED: u32 = 0xf0405a;
pub(crate) const GREEN: u32 = 0x46c56a;

pub(crate) fn rgba(rgb: u32, alpha: f32) -> Vec4 {
    Vec3::from([16, 8, 0].map(|shift| (rgb >> shift & 255) as f32 / 255.0)).extend(alpha)
}

/// 1280×720을 기준으로 한 크기에 곱할 값.
pub(crate) fn scale(ui: &Ui) -> f32 {
    (ui.size.x / 1280.0).min(ui.size.y / 720.0).max(0.5)
}

/// 도트 `n`픽셀짜리 틀의 테두리 폭. `Ui`가 도트를 정수배로 그리므로 같은 규칙으로 맞춘다.
pub(crate) fn dots(n: f32, scale: f32) -> f32 {
    n * whole(scale)
}

/// 원소의 옷을 입은 얼굴과 그 원소의 색. `mood`는 `Mood`의 번호이거나 `HURT`다.
fn face(element: Option<Element>, i: usize, mood: usize) -> (usize, u32) {
    (i * 25 + element.map_or(0, |e| e as usize + 1) * 5 + mood, forms::color(element))
}

/// 그림에서 두 눈의 자리와, 눈을 감을 때 끌어내리는 눈 위의 높이(두 눈 사이가 1). 사람마다 모든 표정이 같은 자리에 있다.
/// 높이가 모자라면 속눈썹이, 넘치면 눈썹이나 앞머리가 눈꺼풀에 번진다.
fn eyes(picture: usize) -> ([f32; 4], f32) {
    match picture {
        ..25 => ([0.453, 0.505, 0.626, 0.543], 0.23),
        25..CAT => ([0.405, 0.5, 0.625, 0.552], 0.23),
        SHADOW..PRINCESS => ([0.388, 0.545, 0.556, 0.547], 0.31),
        PRINCESS..KEEPER | ARI.. => ([0.416, 0.533, 0.646, 0.578], 0.208),
        KEEPER..PALANG => ([0.376, 0.311, 0.617, 0.298], 0.23),
        PALANG..JEKKAK => ([0.433, 0.6, 0.642, 0.603], 0.45),
        JEKKAK..GOLEM => ([0.388, 0.505, 0.56, 0.505], 0.2),
        // 외눈이라 두 번째 눈은 빈 눈구멍의 끝에 둔다.
        GOLEM..CLOUD => ([0.49, 0.645, 0.385, 0.645], 0.6),
        _ => ([0.361, 0.542, 0.674, 0.545], 0.31),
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

/// 나무 틀에 넣은 머그샷과 뒤에 까는 색. `at`과 `size`는 그림의 자리이고 틀은 그 바깥에 두른다.
/// `turn`은 바뀌기 전의 그림과 바뀌는 모습이다.
fn portrait(ui: &mut Ui, (picture, back): (usize, u32), turn: Option<(usize, Change)>, at: Vec2, size: f32, art: f32) {
    let edge = dots(6.0, art);
    let shade = |light: f32| (rgba(back, 1.0) * light).with_w(1.0);
    ui.rect(at, Vec2::splat(size), shade(0.5), 0.0);
    ui.rect(at + size * 0.04, Vec2::splat(size * 0.92), shade(0.92), size);
    match turn {
        Some((from, change)) => ui.face([from, picture], at, Vec2::splat(size), eyes(picture), change),
        None => ui.picture(picture, at, Vec2::splat(size), 0.0, Vec4::ONE),
    }
    ui.frame(Skin::Slot, at.round() - edge, Vec2::splat(size.round() + edge * 2.0), art, Vec4::ONE);
}

/// 규칙이 모르는 것 가운데 화면에 필요한 것.
pub struct Screen<'a> {
    pub settings: &'a Settings,
    /// 두 사람이 지금 입고 있는 원소의 옷.
    pub worn: [Option<Element>; 2],
    /// 시작 화면에서 날아온 뒤 문 앞의 구름이 걷힌 정도.
    pub clear: f32,
}

/// `views`는 `Frame`과 같다. 장면을 바꾸는 막의 밑에 깔릴 것의 수를 돌려준다.
#[allow(clippy::too_many_arguments)]
pub fn draw(ui: &mut Ui, world: &World, views: &[(Pose, Rect)], split: Split, t: f32, devices: [Option<Device>; 2], beasts: [bool; 2], app: Screen) -> usize {
    let k = scale(ui);
    let pad = &app.settings.pad;
    let players: Vec<usize> = (0..2).filter(|&i| world.players[i].is_some()).collect();
    let hidden = world.finished.is_some() && world.place() == Place::Throne && world.talk.is_none();
    let window = world.window(t);
    // 위아래로 나눈 화면에서는 저마다 제 화면 위에 띄운다.
    let second = views.get(1).filter(|_| split.stacked).map(|&(_, (at, _))| at);
    for (n, &(pose, (at, size))) in views.iter().enumerate() {
        let spot = |point| project(pose, (at, size), point);
        let inside = |p: &Vec2| (at.x..at.x + size.x).contains(&p.x) && (at.y..at.y + size.y).contains(&p.y);
        over_enemies(ui, world, t, k, |p| spot(p).filter(inside));
        if world.talk.is_none() && world.menu.is_none() {
            over_folks(ui, world, k, |p| spot(p).filter(inside));
        }
        notices(ui, world, t, k, |p| spot(p).filter(inside));
        // 한 화면이면 두 사람의 안내를 모두 여기에 띄운다.
        let mine = if views.len() == 1 { &players[..] } else { players.get(n).map_or(&[][..], std::slice::from_ref) };
        if !world.paused() {
            learned(ui, world, mine, devices, pad, at, size, t, k);
        }
        for &i in mine.iter().filter(|_| !world.paused()) {
            if let Some(p) = world.players[i].as_ref().filter(|p| p.ring > 0)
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
                partner(ui, i, app.worn[i], (p.prev_pos.lerp(p.pos, t), a.pos.distance(b.pos)), pose, rect, views.len() == 1, k);
            }
        }
    }
    if let [(_, (_, first)), (_, (at, _))] = views {
        let axis = if split.stacked { Vec2::Y } else { Vec2::X };
        let middle = (*first + *at).dot(axis) / 2.0;
        ui.rect(axis * (middle - 2.0 * k), axis * 4.0 * k + axis.yx() * ui.size, rgba(INK, 1.0), 0.0);
    }
    if let Some((_, part)) = window {
        // 문을 비추는 작은 창의 테두리
        let (at, size) = window_rect(ui.size, part, split.stacked);
        let edge = 5.0 * k;
        ui.panel(at - edge, size + edge * 2.0, rgba(INK, 0.0), rgba(CREAM, 1.0), edge, 10.0 * k);
    }
    let world_only = ui.quads.len();
    for &i in players.iter().filter(|_| !hidden) {
        let top = second.filter(|_| i == 1).map_or(0.0, |at| at.y);
        status(ui, world, i, app.worn[i], beasts[i], devices[i], pad, top, k);
    }
    match &world.level.floor {
        _ if players.is_empty() || hidden => {}
        // 상점은 방 하나라 지도가 없고, 바깥의 시계도 멈춰 있다.
        Some(floor) if floor.place == Place::Shop => {}
        Some(floor) => {
            map(ui, world, floor, second.is_some(), k);
            if let Some(boss) = floor.fighting().filter(|_| world.menu.is_none() && world.talk.is_none()) {
                rival(ui, world, boss, k);
            }
        }
        None => progress(ui, world, k),
    }
    if world.talk.is_some() {
        talk(ui, world, app.worn, devices, pad, k);
    } else if world.menu.is_some() {
        menu(ui, world, devices, app.settings, k);
    } else if let Some(time) = world.finished.filter(|_| world.place() == Place::Throne) {
        credits(ui, world, world.since(time), k);
    } else {
        banner(ui, world, &players, devices, k);
    }
    let Some(c) = world.curtain() else { return world_only };
    // 상태판은 화면이 어두워지기 전에 사라지고, 다 열릴 때 돌아온다.
    let shown = (1.0 - c.ticks as f32 / 12.0).max(1.0 - (c.beats.done - c.ticks.min(c.beats.done)) as f32 / 16.0).max(0.0);
    ui.fade(shown);
    let under = ui.quads.len();
    if c.room {
        return under;
    }
    // 문의 밑에 시작 화면의 제목과 같은 글자로 가는 곳을 쓴다.
    let name = c.to.name();
    let size = (84.0 * k).min(ui.size.x * 0.9 / ui.width(name, 1.0));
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
fn partner(ui: &mut Ui, i: usize, worn: Option<Element>, (at, far): (Vec3, f32), pose: Pose, rect: Rect, shared: bool, k: f32) {
    // 위에는 상태판과 지도가 있다.
    let (low, high) = (rect.0 + Vec2::new(52.0, 172.0) * k, rect.0 + rect.1 - Vec2::new(52.0, 84.0) * k);
    let (spot, out) = beacon(pose, rect, at + Vec3::Y * 1.9, (low, high));
    // 화면이 나뉘고 합쳐지는 동안에는 놓을 자리가 없다.
    if out.is_none() && (shared || far < APART) || far < BESIDE || high.cmple(low).any() {
        return;
    }
    let size = if out.is_some() { 25.0 } else { 17.0 } * k;
    let (picture, back) = face(worn, i, Mood::Calm as usize);
    let middle = if out.is_some() { spot } else { spot - Vec2::Y * size * 1.5 };
    ui.pin(middle, size, out.unwrap_or(std::f32::consts::FRAC_PI_2), (rgba(back, 1.0) * 0.9).with_w(1.0), rgba(COLORS[i], 1.0));
    ui.picture(picture, middle - size * 0.86, Vec2::splat(size * 1.72), size, Vec4::ONE);
    // 가리키는 쪽의 반대편에 거리를 적는다.
    let under = out.is_none_or(|angle| angle.sin() > 0.5);
    let label = middle + Vec2::Y * if under { -size * 1.25 - 20.0 * k } else { size * 1.25 };
    outlined(ui, &format!("{far:.0}m"), label, 18.0 * k, rgba(CREAM, 1.0), Align::Center);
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
            ui.gauge(p - Vec2::new(32.0, 6.0) * k, Vec2::new(64.0, 12.0) * k, part, rgba(RED, 1.0), 2.0 * k);
        }
    }
}

/// 아직 안 들은 이야기가 있는 이웃의 머리 위에 느낌표를 띄운다.
fn over_folks(ui: &mut Ui, world: &World, k: f32, spot: impl Fn(Vec3) -> Option<Vec2>) {
    for folk in world.level.floor.iter().flat_map(|f| &f.folks).filter(|f| world.has_news(f.who)) {
        // 째깍은 키가 크고 머리 위로 불이 솟는다.
        let high = if folk.who == Speaker::Boss(Place::Clock) { 4.6 } else { 3.6 };
        if let Some(p) = spot(folk.pos + Vec3::Y * high) {
            outlined(ui, "!", p, 40.0 * k, rgba(GOLD, 1.0), Align::Center);
        }
    }
}

/// 피해와 회복을 그 자리에서 떠오르는 숫자로 보여 준다.
fn notices(ui: &mut Ui, world: &World, t: f32, k: f32, spot: impl Fn(Vec3) -> Option<Vec2>) {
    for n in &world.notices {
        let (text, color, size) = match n.event {
            Event::Pop(_) | Event::Crash(_) | Event::Pick | Event::Fanfare | Event::Slip | Event::Sleep | Event::Kick | Event::Learned(_) | Event::Whistle | Event::Secret => continue,
            Event::Bought => ("잘 쓰게.".into(), CREAM, 26.0),
            Event::Weak(d) => (format!("약점! {d:.0}"), GOLD, 32.0),
            Event::Guarded => ("막혔다".into(), 0xcdb8ff, 22.0),
            Event::Downed => ("격추!".into(), GOLD, 40.0),
            Event::Broken => ("무너졌다!".into(), GOLD, 36.0),
            Event::Damage(d) => (format!("{d:.0}"), CREAM, 24.0),
            Event::Hurt(d) => (format!("-{d:.0}"), RED, 28.0),
            Event::Heal(h) => (format!("+{h:.0}"), GREEN, 28.0),
            Event::LevelUp => ("레벨 업!".into(), GOLD, 34.0),
            // 시험 방은 저장하지 않는다.
            Event::Saved if world.trial() => ("불을 밝혔다".into(), CREAM, 26.0),
            Event::Saved => ("여기에 저장했다".into(), CREAM, 26.0),
            Event::Knock(hits) => (format!("{hits}번!"), CREAM, 26.0),
            Event::Prize(prize, relay) => {
                let extra = if relay > 0 { format!("  번갈아 치기 +{relay}냥") } else { String::new() };
                let prize = match prize {
                    Prize::Coins(coins) => format!("동전 {coins}냥"),
                    Prize::Xp(xp) => format!("경험치 {xp}"),
                    Prize::Point => "둘 다 성장 점수 1".into(),
                };
                (prize + &extra, GOLD, 34.0)
            }
            Event::Locked(skill) => (format!("{}: {}에서 배운다", skill.name(), school(skill, world.place())), CREAM, 22.0),
        };
        let age = (world.tick - n.tick) as f32 + t;
        let part = age / n.event.ticks() as f32;
        let Some(p) = spot(n.pos + Vec3::Y * (1.2 + part * 1.4)) else { continue };
        outlined(ui, &text, p, size * k, rgba(color, (2.0 - part * 2.0).min(1.0)), Align::Center);
    }
}

/// 아직 없는 능력을 배우는 곳. 지금 `here`에 있다.
fn school(skill: Skill, here: Place) -> &'static str {
    match (skill, here) {
        (Skill::WallKick | Skill::DoubleJump, Place::Rooms) | (Skill::Beast, Place::Garden) => "이곳",
        (Skill::Hook, Place::Clock | Place::Crystal) | (Skill::Pound, Place::Clock) | (Skill::Dash, Place::Crystal) => "이곳",
        (Skill::WallKick | Skill::DoubleJump, _) => "정원의 돌문 너머",
        (Skill::Beast, _) => "바람의 정원",
        (Skill::Hook, _) => "태엽 탑이나 수정 온실",
        (Skill::Pound, _) => "태엽 탑",
        (Skill::Dash, _) => "수정 온실",
    }
}

/// 배운 능력을 쓰는 법.
fn lesson(skill: Skill, i: usize, b: &Buttons) -> String {
    match (skill, i) {
        (Skill::WallKick, _) => format!("거친 벽에 닿은 채 {}", b.jump),
        (Skill::DoubleJump, _) => format!("공중에서 {} 한 번 더", b.jump),
        (Skill::Beast, 0) => format!("{} 누르고 있기  구르기", b.roll),
        (Skill::Beast, _) => format!("공중에서 {} 누르고 있기  날기", b.special),
        (Skill::Hook, _) => format!("고리를 보고 {}", b.special),
        (Skill::Dash, _) => format!("{} 키로 돌진해 수정을 깬다", b.dash),
        (Skill::Pound, 0) => format!("공중에서 {}", b.special),
        (Skill::Pound, _) => "1P가 쓰는 능력".into(),
    }
}

/// 배운 능력은 둘이 함께 얻으므로, 구슬에서 멀리 있는 사람의 화면에도 띄운다.
fn learned(ui: &mut Ui, world: &World, mine: &[usize], devices: [Option<Device>; 2], pad: &Binds, at: Vec2, size: Vec2, t: f32, k: f32) {
    // 문을 비추는 작은 창이 떠 있으면 그 밑에 띄운다.
    let low = if world.window(t).is_some() { 384.0 * k } else { 0.0 };
    let mut p = at + Vec2::new(size.x / 2.0, (size.y * 0.3).max(low).min(size.y * 0.55));
    for n in &world.notices {
        let Event::Learned(skill) = n.event else { continue };
        let part = ((world.tick - n.tick) as f32 + t) / n.event.ticks() as f32;
        let fade = (3.0 - part * 3.0).min(1.0);
        outlined(ui, &format!("배웠다: {}", skill.name()), p, 34.0 * k, rgba(GOLD, fade), Align::Center);
        p.y += 44.0 * k;
        for &i in mine {
            let how = lesson(skill, i, &buttons(devices[i], pad));
            let text = if mine.len() > 1 { format!("{}P  {how}", i + 1) } else { how };
            outlined(ui, &text, p, 22.0 * k, rgba(CREAM, fade), Align::Center);
            p.y += 30.0 * k;
        }
        p.y += 12.0 * k;
    }
}

/// 밝은 배경 위에서도 읽히게 어두운 테두리를 두른다.
pub(crate) fn outlined(ui: &mut Ui, text: &str, at: Vec2, size: f32, color: Vec4, align: Align) -> f32 {
    let far = size * 0.06;
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        ui.text(text, at + Vec2::new(x, y) * far, size, rgba(INK, color.w), align);
    }
    ui.text(text, at, size, color, align)
}

/// 1P는 왼쪽 위, 2P는 오른쪽 위. `top`은 그 사람의 화면이 시작하는 높이다.
#[allow(clippy::too_many_arguments)]
fn status(ui: &mut Ui, world: &World, i: usize, worn: Option<Element>, beast: bool, device: Option<Device>, pad: &Binds, top: f32, k: f32) {
    let hero: &Hero = &world.heroes[i];
    let art = 2.0 * k;
    let size = Vec2::new(356.0, 112.0) * k;
    let x = if i == 0 { 12.0 * k } else { ui.size.x - size.x - 12.0 * k };
    let at = Vec2::new(x, top + 12.0 * k);
    ui.frame(Skin::Paper, at, size, art, Vec4::ONE);
    let part = hero.hp / hero.max_hp();
    let (picture, back) = face(worn, i, if part <= 0.25 { HURT } else { Mood::Calm as usize });
    // 동물 그림에는 원소의 옷이 없으므로 옷을 입었으면 얼굴을 그대로 둔다.
    portrait(ui, (if beast && worn.is_none() { CAT + i } else { picture }, back), None, at + 18.0 * k, 76.0 * k, art);

    let left = at + Vec2::new(116.0, 0.0) * k;
    let ink = rgba(INK, 1.0);
    ui.text(&format!("{}P", i + 1), left + Vec2::new(0.0, 15.0) * k, 21.0 * k, rgba([0xb35a00, 0x1a63a0][i], 1.0), Align::Left);
    ui.text(&format!("Lv {}", world.party.level), left + Vec2::new(36.0, 17.0) * k, 18.0 * k, ink, Align::Left);
    if hero.points > 0 {
        ui.icon(Icon::Star, left + Vec2::new(96.0, 10.0) * k, dots(16.0, art), Vec4::ONE);
        ui.text(&format!("성장 {}", hero.points), left + Vec2::new(130.0, 17.0) * k, 18.0 * k, rgba(RUST, 1.0), Align::Left);
    }
    // 위험할 때는 깜박인다.
    let color = if part > 0.5 {
        GREEN
    } else if part > 0.25 {
        GOLD
    } else if (world.tick / 12).is_multiple_of(2) {
        RED
    } else {
        0xffa0ae
    };
    ui.icon(Icon::Heart, left + Vec2::new(-2.0, 37.0) * k, dots(16.0, art), Vec4::ONE);
    ui.gauge(left + Vec2::new(32.0, 41.0) * k, Vec2::new(188.0, 24.0) * k, part, rgba(color, 1.0), art);
    let label = format!("{:.0} / {:.0}", hero.hp.ceil(), hero.max_hp());
    outlined(ui, &label, left + Vec2::new(126.0, 45.0) * k, 15.0 * k, rgba(0xffffff, 1.0), Align::Center);
    let xp = world.party.xp as f32 / world.party.goal() as f32;
    ui.gauge(left + Vec2::new(32.0, 65.0) * k, Vec2::new(188.0, 8.0) * k, xp, rgba(0xa98bff, 1.0), k);
    ui.icon(wand(hero.weapon), left + Vec2::new(-2.0, 70.0) * k, dots(16.0, art), Vec4::ONE);
    ui.text(WEAPONS[hero.weapon].name, left + Vec2::new(36.0, 77.0) * k, 18.0 * k, ink, Align::Left);
    if world.party.weapons.len() > 1 {
        // 긴 버튼 이름은 무기 이름을 덮지 않게 버튼만 적고, 그래도 넘치면 줄인다.
        let swap = buttons(device, pad).swap;
        let room = (220.0 - 36.0 - 8.0) * k - ui.width(WEAPONS[hero.weapon].name, 18.0 * k);
        let long = format!("{swap} 바꾸기");
        let help = if ui.width(&long, 16.0 * k) <= room { long } else { swap };
        let size = 16.0 * k * (room / ui.width(&help, 16.0 * k)).min(1.0);
        ui.text(&help, left + Vec2::new(220.0 * k, 85.0 * k - size / 2.0), size, rgba(RUST, 1.0), Align::Right);
    }
}

pub(crate) fn wand(weapon: usize) -> Icon {
    [
        Icon::WandPlain,
        Icon::WandFan,
        Icon::WandEarth,
        Icon::WandHopper,
        Icon::WandStar,
        Icon::WandWind,
        Icon::WandFire,
        Icon::WandWater,
    ][weapon]
}

/// 가 본 방만 밝힌다. 숨은 상점은 찾기 전에는 그리지 않는다. 낮은 화면에서는 `aside`로 구석에 둔다.
fn map(ui: &mut Ui, world: &World, floor: &Floor, aside: bool, k: f32) {
    let size = Vec2::new(360.0, 62.0) * k;
    let art = 2.0 * k;
    let at = Vec2::new((ui.size.x - size.x) * if aside { 1.0 } else { 0.5 } - if aside { 28.0 * k } else { 0.0 }, 28.0 * k);
    ui.frame(Skin::Paper, at - 16.0 * k, size + Vec2::new(32.0, 68.0) * k, art, Vec4::ONE);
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
    // 작은 그림은 도트 하나를 화면 픽셀 하나로 그려 자리를 덜 차지하게 한다.
    let small = dots(16.0, k);
    let spot = |p: Vec3| {
        let part = Vec2::new((p.x - west) / (east - west), (p.z - north) / (south - north));
        at + part.clamp(Vec2::ZERO, Vec2::ONE) * size
    };
    let dot = |ui: &mut Ui, p: Vec3, wide: f32, color: u32| {
        ui.rect(spot(p) - wide * k / 2.0, Vec2::splat(wide * k), rgba(color, 1.0), wide * k / 2.0);
    };
    let ground = match floor.place {
        Place::Hub | Place::Garden | Place::Rooms | Place::Shop => 0x6fae58,
        Place::Clock => 0xc98f4e,
        Place::Crystal => 0x5fb5a8,
        Place::Heart => 0x7a6aa8,
        Place::Throne => 0xb08fd0,
    };
    for n in (0..floor.visited.len()).filter(|&n| here.is_none_or(|h| h == n)) {
        let pair = floor.span(n);
        let (a, b) = (spot(Vec3::new(pair[0], 0.0, north)), spot(Vec3::new(pair[1], 0.0, south)));
        let (a, wide) = (a + 1.5 * k, b - a - 3.0 * k);
        if floor.visited[n] {
            ui.rect(a, wide, rgba(ground, 0.6), 6.0 * k);
        } else {
            ui.rect(a, wide, rgba(0x7a5230, 0.35), 6.0 * k);
            ui.text("?", a + Vec2::new(wide.x / 2.0, 18.0 * k), 24.0 * k, rgba(INK, 0.6), Align::Center);
        }
    }
    let seen = |p: &Vec3| floor.visited[floor.room(*p)] && here.is_none_or(|h| floor.room(*p) == h);
    floor.coins.iter().filter(|p| seen(p)).for_each(|&p| dot(ui, p, 4.0, GOLD));
    let ripe = world.level.fruits.iter().filter(|f| f.ripe_at <= world.tick).map(|f| f.pos);
    let foes = world.level.enemies.iter().filter(|e| e.alive).map(|e| e.pos);
    let mark = |ui: &mut Ui, icon: Icon, p: Vec3, tint: Vec4| ui.icon(icon, spot(p) - small / 2.0, small, tint);
    let exit = world.level.at(world.level.length() - 1.0);
    if floor.place != Place::Hub && floor.last.is_none() && seen(&exit) {
        mark(ui, Icon::Door, exit, Vec4::ONE);
    }
    for door in floor.doors.iter().filter(|d| world.level.shown(d) && (!floor.tall || seen(&d.pos))) {
        let tint = if door.to.open(&world.party) { Vec4::ONE } else { Vec4::new(0.5, 0.5, 0.5, 0.8) };
        mark(ui, if door.to == Place::Shop { Icon::Home } else if world.party.cleared.contains(&door.to) { Icon::Star } else { Icon::Door }, door.pos, tint);
    }
    for passage in &floor.passages {
        let tint = if world.passable(passage) { Vec4::ONE } else { Vec4::new(0.5, 0.5, 0.5, 0.8) };
        passage.ends.iter().map(|e| e.0).filter(seen).for_each(|p| mark(ui, Icon::Door, p, tint));
    }
    for (n, p) in floor.camps.iter().enumerate().filter(|(_, p)| seen(p)) {
        let tint = if floor.camp == Some(n) { Vec4::ONE } else { Vec4::new(0.55, 0.55, 0.55, 0.8) };
        mark(ui, Icon::Flag, *p, tint);
    }
    ripe.filter(seen).for_each(|p| mark(ui, Icon::Berry, p, Vec4::ONE));
    foes.filter(seen).for_each(|p| mark(ui, Icon::Foe, p, Vec4::ONE));
    floor.key.iter().filter(|p| seen(p)).for_each(|&p| mark(ui, Icon::Key, p, Vec4::ONE));
    people(ui, world, k, spot);

    let line = at + Vec2::new(0.0, 74.0) * k;
    ui.icon(Icon::Coin, line - Vec2::new(0.0, 7.0) * k, dots(16.0, art), Vec4::ONE);
    ui.text(&world.party.purse.to_string(), line + Vec2::new(36.0, 0.0) * k, 18.0 * k, rgba(INK, 1.0), Align::Left);
    let quest = match &floor.boss {
        _ if let Some(goal) = sim::castle::goal(world) => goal,
        _ if floor.key.is_some() => "열쇠를 찾자",
        Some(b) if b.hp > 0.0 && !b.awake => "오른쪽 끝으로 가자",
        Some(b) if b.hp > 0.0 => "보스를 이기자",
        Some(_) if !floor.signed => "팻말을 밑에서 뛰어 치자",
        Some(_) if floor.place == Place::Heart => "옥좌로 올라가는 문으로",
        Some(_) if floor.place == Place::Throne => "공주님과 문으로 가자",
        Some(_) => "출구로 가자",
        None => floor.place.name(),
    };
    ui.text(quest, line + Vec2::new(194.0, 0.0) * k, 18.0 * k, rgba(INK, 1.0), Align::Center);
    ui.text(&clock(world.time()), at + Vec2::new(358.0, 74.0) * k, 18.0 * k, rgba(INK, 0.92), Align::Right);
}

/// 보스의 이름, 체력, 약점.
fn rival(ui: &mut Ui, world: &World, boss: &Boss, k: f32) {
    let size = Vec2::new(560.0, 26.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, ui.size.y - 40.0 * k);
    ui.gauge(at, size, boss.hp / boss.max, rgba(if boss.shield > 0 || boss.guard { 0xb9a8e0 } else if boss.open() { GOLD } else { RED }, 1.0), 2.0 * k);
    // 단계가 바뀌는 자리
    for (n, turn) in boss.turns().iter().enumerate() {
        // 크게 모습을 바꾸는 자리는 굵다.
        let wide = if boss.changes().contains(&(n as u32 + 1)) { 4.0 } else { 1.5 } * k;
        ui.rect(at + Vec2::new(size.x * turn - wide / 2.0, 4.0 * k), Vec2::new(wide, size.y - 8.0 * k), rgba(CREAM, 0.9), 0.0);
    }
    outlined(ui, &format!("{} / {}단계", boss.phase + 1, sim::boss::STEPS), at + Vec2::new(-14.0 * k, 4.0 * k), 17.0 * k, rgba(CREAM, 1.0), Align::Right);
    if boss.grip > 0.0 {
        // 나는 동안 버티는 힘. 다 깎으면 떨어진다.
        let wide = Vec2::new(220.0, 10.0) * k;
        ui.gauge(at + Vec2::new((size.x - wide.x) / 2.0, -52.0 * k), wide, boss.grip / boss.grip_max.max(1.0), rgba(0x8fe0ff, 1.0), 2.0 * k);
    }
    let props = world.level.floor.as_ref().map_or(&[][..], |f| &f.props);
    // 폭탄에 맞아 비틀거려도 갑옷이 남아 있으면 푸는 법을 알린다.
    let hint = if boss.dazed > 0 && boss.open() { Some("지금이다! 몰아쳐라") } else { boss.hint(props) };
    if let Some(hint) = hint {
        outlined(ui, hint, at + Vec2::new(size.x / 2.0, -30.0 * k), 20.0 * k, rgba(GOLD, 1.0), Align::Center);
    }
    // 막대 위에 따로 두면 아래쪽에 선 사람을 가린다.
    outlined(ui, boss.name(), at + Vec2::new(size.x / 2.0, 4.0 * k), 18.0 * k, rgba(CREAM, 1.0), Align::Center);
    // 아직 없는 원소를 알려 주면 찾아 헤맨다.
    if !world.party.weapons.iter().any(|&w| WEAPONS[w].bubble.element == Some(boss.weakness())) {
        return;
    }
    let (weak, color) = (format!("약점 {}", forms::name(boss.weakness())), rgba(forms::color(Some(boss.weakness())), 1.0));
    if boss.kind == Place::Throne && boss.form() == 3 {
        // 동작마다 약점이 바뀌므로 들어야 할 대롱까지 크게 보인다.
        let icon = WEAPONS.iter().position(|w| w.bubble.element == Some(boss.weakness())).expect("원소마다 대롱이 있다");
        let side = dots(16.0, 2.0 * k);
        ui.icon(wand(icon), at + Vec2::new(size.x + 14.0 * k, 26.0 * k - side), side, Vec4::ONE);
        outlined(ui, &weak, at + Vec2::new(size.x + 20.0 * k + side, 0.0), 24.0 * k, color, Align::Left);
        return;
    }
    outlined(ui, &weak, at + Vec2::new(size.x + 14.0 * k, 4.0 * k), 17.0 * k, color, Align::Left);
}

/// 시험 코스는 길이 하나라 어디까지 왔는지만 보여 준다.
fn progress(ui: &mut Ui, world: &World, k: f32) {
    let size = Vec2::new(360.0, 8.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, 30.0 * k);
    ui.rect(at, size, rgba(INK, 0.7), 4.0 * k);
    let level = &world.level;
    people(ui, world, k, |p| at + Vec2::new(level.progress(p) / level.length(), 0.5) * size);
}

fn people(ui: &mut Ui, world: &World, k: f32, spot: impl Fn(Vec3) -> Vec2) {
    for (i, p) in world.players.iter().enumerate() {
        let Some(p) = p else { continue };
        let at = spot(p.pos);
        ui.panel(at - 7.0 * k, Vec2::splat(14.0 * k), rgba(COLORS[i], 1.0), rgba(0xffffff, 1.0), 2.5 * k, 7.0 * k);
    }
}

fn clock(tick: u32) -> String {
    let seconds = (tick as f32 * DT) as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// 상점 물건, 문, 공 앞에 서면 무엇을 할 수 있는지 알려 준다.
fn offer(ui: &mut Ui, world: &World, i: usize, device: Option<Device>, pad: &Binds, at: Vec2, size: Vec2, k: f32) {
    let (Some(floor), Some(p)) = (&world.level.floor, &world.players[i]) else { return };
    if let Some(door) = world.level.door(p.pos) {
        let open = door.to.open(&world.party);
        let about = if !open && door.to == Place::Throne {
            "성의 심장에서 사락을 이겨야 열린다"
        } else if !open {
            "바람, 불, 물의 원소를 모두 되찾아야 열린다"
        } else if world.solo() {
            "안으로 들어간다"
        } else {
            "둘이 함께 들어간다"
        };
        let call = if open { format!("{}  들어가기", buttons(device, pad).special) } else { "잠겨 있다".into() };
        // 상점 안의 문은 바깥으로 나간다.
        let (name, about, call) = if floor.place == Place::Shop {
            ("바깥으로", if world.solo() { "있던 자리로 돌아간다" } else { "둘이 함께 나간다" }, format!("{}  나가기", buttons(device, pad).special))
        } else {
            (door.to.name(), about, call)
        };
        card(ui, name, about, &call, open, at, size, k);
        return;
    }
    if let Some(folk) = world.neighbor(p.pos) {
        let about = if world.has_news(folk.who) { "할 이야기가 있나 보다" } else { "들은 이야기를 다시 듣는다" };
        let call = format!("{}  이야기하기", buttons(device, pad).special);
        card(ui, person(world, [None; 2], folk.who, 0).0, about, &call, true, at, size, k);
        return;
    }
    let line = |ui: &mut Ui, help: &str| outlined(ui, help, at + Vec2::new(size.x / 2.0, size.y - 64.0 * k), 24.0 * k, rgba(CREAM, 1.0), Align::Center);
    if let Some((n, side)) = floor.passage(p.pos).filter(|_| p.active() && p.ground.is_some()) {
        let door = &floor.passages[n];
        if floor.place == Place::Garden {
            // 문이 많은 정원은 가는 곳의 이름과 열리는 까닭을 적는다.
            let open = world.passable(door);
            let (name, lock) = sim::garden::door(world, n, side);
            let about = if !open { lock } else if world.solo() { "안으로 들어간다" } else { "둘이 함께 들어간다" };
            let call = if open { format!("{}  들어가기", buttons(device, pad).special) } else { "잠겨 있다".into() };
            card(ui, name, about, &call, open, at, size, k);
            return;
        }
        let help = match door.skill.filter(|&s| !world.can(s)) {
            _ if world.passable(door) => format!("{}  {}들어가기", buttons(device, pad).special, if world.solo() { "" } else { "함께 " }),
            Some(skill) => format!("잠긴 문  필요한 능력: {}", skill.name()),
            None => "잠긴 문  같은 색 스위치를 켜면 열린다".into(),
        };
        line(ui, &help);
        return;
    }
    let Some(good) = floor.offer(p.pos, &world.party) else {
        // 공으로 할 수 있는 일을 한 줄로 알려 준다.
        let Some((_, on)) = world.ball_near(p.pos, p.facing).filter(|_| p.active() && p.ground.is_some()) else { return };
        let b = buttons(device, pad);
        let help = match (on, p.ride) {
            (true, Some(_)) => format!("{}  멈추기     {}  뛰어내리기", b.special, b.jump),
            (true, None) => format!("{}  타고 구르기", b.special),
            (false, _) => format!("{}  차기", b.special),
        };
        line(ui, &help);
        return;
    };
    let (name, about) = match good.ware {
        Ware::Lens => ("돋보기", "숨은 발판의 윤곽이 보인다"),
        Ware::Boots => ("용수철 장화", "더 높이 뛴다"),
        Ware::Basket => ("과일 바구니", "과일이 1.5배로 회복시킨다"),
        Ware::Cake => ("힘나는 케이크", "둘 다 성장 점수를 하나 얻는다"),
        Ware::Weapon(w) => (WEAPONS[w].name, WEAPONS[w].about),
    };
    let enough = world.party.purse >= good.price;
    let price = if enough { format!("{}  {}냥", buttons(device, pad).special, good.price) } else { format!("{}냥 모자라요", good.price - world.party.purse) };
    card(ui, name, about, &price, enough, at, size, k);
}

/// 화면 아래에 뜨는 안내. `at`과 `size`는 그 사람의 화면이다.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut Ui, name: &str, about: &str, call: &str, good: bool, at: Vec2, size: Vec2, k: f32) {
    let wide = Vec2::new(460.0, 104.0) * k;
    let at = at + Vec2::new((size.x - wide.x) / 2.0, size.y - wide.y - 20.0 * k);
    ui.frame(Skin::Paper, at, wide, 2.0 * k, Vec4::ONE);
    ui.text(name, at + Vec2::new(28.0, 22.0) * k, 24.0 * k, rgba(INK, 1.0), Align::Left);
    ui.text(about, at + Vec2::new(28.0, 58.0) * k, 18.0 * k, rgba(INK, 0.92), Align::Left);
    ui.text(call, at + Vec2::new(432.0, 24.0) * k, 20.0 * k, rgba(if good { 0x1c7030 } else { 0xb3202c }, 1.0), Align::Right);
}

pub(crate) struct Buttons {
    pub jump: String,
    pub attack: String,
    pub special: String,
    pub dash: String,
    pub roll: String,
    pub swap: String,
    pub menu: String,
}

pub(crate) fn buttons(device: Option<Device>, pad: &Binds) -> Buttons {
    let [jump, attack, special, dash, roll, swap, menu] = match device {
        Some(Device::Pad(_)) => [Deed::Jump, Deed::Attack, Deed::Special, Deed::Dash, Deed::Roll, Deed::Swap, Deed::Menu].map(|d| pad.label(d)),
        Some(Device::Keyboard(1)) => ["Enter", ".", "/", ",", "오른쪽 Shift", ";", "Backspace"].map(str::to_owned),
        _ => ["Space", "F", "G", "E", "왼쪽 Shift", "Q", "Tab"].map(str::to_owned),
    };
    Buttons { jump, attack, special, dash, roll, swap, menu }
}

/// 리본에 얹은 제목. `at`은 리본 위쪽 가운데다.
pub(crate) fn title(ui: &mut Ui, text: &str, at: Vec2, size: f32, least: f32, k: f32) {
    let wide = (ui.width(text, size) + dots(64.0, 2.0 * k)).max(least);
    ui.ribbon(at - Vec2::X * wide / 2.0, wide, 2.0 * k);
    let middle = at + Vec2::Y * (dots(15.0, 2.0 * k) - size * 0.55);
    outlined(ui, text, middle, size, rgba(CREAM, 1.0), Align::Center);
}

/// 말하는 이의 이름과 머그샷.
fn person(world: &World, worn: [Option<Element>; 2], who: Speaker, mood: usize) -> (&'static str, (usize, u32)) {
    match who {
        Speaker::One => ("1P", face(worn[0], 0, mood)),
        Speaker::Two => ("2P", face(worn[1], 1, mood)),
        Speaker::Keeper => ("모리", (KEEPER + mood, 0xf0a878)),
        Speaker::Shadow => ("???", (SHADOW + mood, 0x8f86c8)),
        Speaker::Princess => ("아리 공주", (PRINCESS + mood, 0xa8dcff)),
        Speaker::Boss(Place::Garden) => ("팔랑", (PALANG + mood, forms::color(Some(Element::Wind)))),
        Speaker::Boss(Place::Clock) => ("째깍", (JEKKAK + mood, forms::color(Some(Element::Fire)))),
        Speaker::Boss(Place::Crystal) => ("반짝", (GOLEM + mood, forms::color(Some(Element::Water)))),
        Speaker::Boss(Place::Throne) => ("무지개 공주 아리", (ARI + mood, 0xc9a4f0)),
        // 이기기 전에는 두건 속을 보여 주지 않는다.
        Speaker::Boss(_) if world.level.floor.as_ref().and_then(|f| f.boss.as_ref()).is_some_and(|b| b.kind == Place::Heart && b.hp > 0.0) => ("사락", (SHADOW + mood, 0x8f86c8)),
        Speaker::Boss(_) => ("꼬마 구름", (CLOUD + mood, 0x8fb4f0)),
    }
}

fn talk(ui: &mut Ui, world: &World, worn: [Option<Element>; 2], devices: [Option<Device>; 2], pad: &Binds, k: f32) {
    let Some(talk) = world.talk.as_ref().filter(|t| t.wait == 0) else { return };
    let line = talk.line();
    let (name, picture) = person(world, worn, line.who, line.mood as usize);
    let (_, (from, _)) = person(world, worn, line.who, talk.before() as usize);
    let turn = change(talk.age as f32 * DT).filter(|_| from != picture.0).map(|c| (from, c));
    let size = Vec2::new(1040.0, 196.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, ui.size.y - size.y - 24.0 * k);
    ui.frame(Skin::Paper, at, size, 3.0 * k, Vec4::ONE);
    // 머그샷은 상자보다 조금 크게 두어 튀어나와 보인다.
    portrait(ui, picture, turn, at + Vec2::new(38.0, -38.0) * k, 192.0 * k, 3.0 * k);
    let text = at + Vec2::new(256.0, 0.0) * k;
    title(ui, name, text + Vec2::new(108.0, -34.0) * k, 24.0 * k, 180.0 * k, k);
    ui.wrapped(line.text, text + Vec2::new(8.0, 44.0) * k, 730.0 * k, 28.0 * k, rgba(INK, 1.0), talk.shown());
    if talk.typed() {
        let blink = if talk.ticks / 20 % 2 == 0 { 0.75 } else { 0.4 };
        ui.icon(Icon::Arrow, at + Vec2::new(968.0, 106.0 - blink * 16.0) * k, dots(16.0, 2.0 * k), Vec4::ONE);
        let b = buttons(devices[usize::from(world.players[0].is_none())], pad);
        let help = format!("{}: 다음   {}: 건너뛰기", b.jump, b.dash);
        ui.text(&help, at + Vec2::new(1000.0, 150.0) * k, 17.0 * k, rgba(INK, blink), Align::Right);
    }
}

fn menu(ui: &mut Ui, world: &World, devices: [Option<Device>; 2], settings: &Settings, k: f32) {
    let Some(rows) = world.menu else { return };
    let pad = &settings.pad;
    // 줄이 늘어도 아래의 설명을 가리지 않는다.
    let step = 414.0 / world.rows().len() as f32;
    ui.rect(Vec2::ZERO, ui.size, rgba(INK, 0.55), 0.0);
    let players: Vec<usize> = (0..2).filter(|&i| world.players[i].is_some()).collect();
    let size = Vec2::new(540.0, 640.0) * k;
    let gap = 24.0 * k;
    let left = (ui.size.x - size.x * players.len() as f32 - gap * (players.len() - 1) as f32) / 2.0;
    for (n, &i) in players.iter().enumerate() {
        let hero = &world.heroes[i];
        let at = Vec2::new(left + (size.x + gap) * n as f32, (ui.size.y - size.y) / 2.0);
        ui.frame(Skin::Paper, at, size, 3.0 * k, Vec4::ONE);
        portrait(ui, face(WEAPONS[hero.weapon].bubble.element, i, if hero.points > 0 { Mood::Happy } else { Mood::Calm } as usize), None, at + Vec2::new(38.0, 38.0) * k, 80.0 * k, 2.0 * k);
        ui.text(&format!("{}P  레벨 {}", i + 1, world.party.level), at + Vec2::new(142.0, 30.0) * k, 28.0 * k, rgba(INK, 1.0), Align::Left);
        ui.text(&format!("성장 점수 {}", hero.points), at + Vec2::new(142.0, 66.0) * k, 20.0 * k, rgba(RUST, 1.0), Align::Left);
        let weapon = &WEAPONS[hero.weapon];
        let about = format!("{}: {}", weapon.name, weapon.about);
        ui.text(&about, at + Vec2::new(142.0, 97.0) * k, 16.0 * k, rgba(INK, 0.92), Align::Left);
        for (n, &choice) in world.rows().iter().enumerate() {
            let at = at + Vec2::new(36.0, 142.0 + n as f32 * step) * k;
            let (icon, name, value) = row(world, settings, i, choice);
            let idle = choice == Choice::Home && !world.can_go_home();
            let ink = rgba(INK, if idle { 0.4 } else { 1.0 });
            ui.frame(if rows[i] == n { Skin::Chosen } else { Skin::Plate }, at, Vec2::new(468.0, step - 4.0) * k, 2.0 * k, Vec4::ONE);
            ui.icon(icon, at + Vec2::new(14.0, (step - 36.0) / 2.0) * k, dots(16.0, 2.0 * k), Vec4::ONE.with_w(ink.w));
            ui.text(name, at + Vec2::new(58.0, (step - 21.0) / 2.0) * k, 20.0 * k, ink, Align::Left);
            ui.text(&value, at + Vec2::new(450.0, (step - 21.0) / 2.0) * k, 20.0 * k, ink, Align::Right);
        }
        // 고른 줄의 설명만 보여 주어 글이 많아 보이지 않게 한다.
        let about = match world.rows()[rows[i]] {
            Choice::Home if !world.can_go_home() => "안뜰에 가 본 뒤부터 쓸 수 있다",
            Choice::Home if world.place() == Place::Rooms && world.sure[i] => "한 번 더 누르면 정원으로 돌아간다",
            Choice::Home if world.place() == Place::Garden && world.sure[i] => "한 번 더 누르면 돌아간다. 정원과 새 방에서 한 일은 사라진다",
            Choice::Home if world.sure[i] => "한 번 더 누르면 돌아간다. 이 층에서 한 일은 사라진다",
            Choice::Quit if world.sure[i] => "한 번 더 누르면 저장하고 끝낸다",
            Choice::Stat(stat) => STATS[stat as usize].2,
            Choice::Drain => "끄면 느긋하게 둘러볼 수 있다 (둘 다 적용)",
            Choice::Music | Choice::Effects => "왼쪽과 오른쪽으로 조절한다",
            Choice::Screen => "창과 전체 화면을 바꾼다",
            Choice::Pads => "연결을 확인하고 버튼을 바꾼다",
            Choice::Calm => "시점을 바꾸지 않고 되도록 뒤에서 따라간다",
            Choice::Home if world.place() == Place::Rooms => "정원으로 나간다. 안뜰로 가기 전에는 이어서 할 수 있다",
            Choice::Home => "층을 그만두고 다른 층을 고른다",
            Choice::Quit => "지금까지 한 일을 저장하고 끝낸다",
        };
        ui.text(about, at + Vec2::new(270.0, 562.0) * k, 17.0 * k, rgba(RUST, 1.0), Align::Center);
        let b = buttons(devices[i], pad);
        let leave = match devices[i] {
            _ if i == 0 => "",
            Some(Device::Pad(_)) => "   Select: 나가기",
            _ => "   Delete: 나가기",
        };
        let help = match devices[i] {
            None => "연결이 끊겼다. 패드 A나 키보드 점프를 누르면 이어서 한다".to_owned(),
            _ => format!("위아래: 고르기   {}: 누르기   {}: 닫기{leave}", b.jump, b.menu),
        };
        ui.text(&help, at + Vec2::new(270.0, 590.0) * k, 16.0 * k, rgba(INK, 0.92), Align::Center);
    }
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
        Choice::Home => (Icon::Home, if world.place() == Place::Rooms && !world.trial() { "정원으로 돌아가기" } else { "안뜰로 돌아가기" }, String::new()),
        Choice::Pads => (Icon::Gear, "컨트롤러", String::new()),
        Choice::Quit => (Icon::Exit, "저장하고 끝내기", String::new()),
        _ => setting(settings, choice),
    }
}

/// 시작 화면과 게임 안의 메뉴가 함께 쓰는 설정의 줄.
pub(crate) fn setting(settings: &Settings, choice: Choice) -> (Icon, &'static str, String) {
    let level = |v: i32| if v == 0 { "끔".to_owned() } else { format!("{v} / {STEPS}") };
    match choice {
        Choice::Music => (Icon::Sound, "음악", level(settings.music)),
        Choice::Effects => (Icon::Gear, "효과음", level(settings.effects)),
        Choice::Screen => (Icon::Screen, "전체 화면", on(settings.full)),
        Choice::Calm => (Icon::Screen, "흔들림이 적은 화면", on(settings.calm)),
        _ => unreachable!("설정이 아닌 줄: {choice:?}"),
    }
}

/// 마지막 층을 깬 뒤 올라가는 이름들.
fn credits(ui: &mut Ui, world: &World, seconds: f32, k: f32) {
    ui.rect(Vec2::ZERO, ui.size, rgba(INK, (seconds * 0.4).min(0.72)), 0.0);
    let middle = ui.size.x / 2.0;
    let time = format!("걸린 시간 {}   레벨 {}   기절 {}번", clock(world.tick - (seconds / DT).round() as u32), world.party.level, world.faints);
    let lines: [(&str, f32, u32); 17] = [
        (TITLE, 72.0, GOLD),
        ("성은 다시 하늘에 섰고, 모두가 돌아가며 밤노래를 이었다", 28.0, CREAM),
        (&time, 22.0, CREAM),
        ("", 40.0, CREAM),
        ("모형과 동작", 22.0, GOLD),
        ("LapaModels   Kilutica 3d   Quaternius", 24.0, CREAM),
        ("", 24.0, CREAM),
        ("화면 틀의 바탕", 22.0, GOLD),
        ("Kenney", 24.0, CREAM),
        ("", 24.0, CREAM),
        ("글꼴", 22.0, GOLD),
        ("Hahmlet", 24.0, CREAM),
        ("", 24.0, CREAM),
        ("그리고", 22.0, GOLD),
        ("끝까지 올라와 준 그대에게", 24.0, CREAM),
        ("", 60.0, CREAM),
        ("이제 그대는 쉬어라. 남은 밤은 우리가 지키마.", 40.0, GOLD),
    ];
    let mut y = ui.size.y - seconds * 58.0 * k;
    for (text, size, color) in lines {
        if (-size * k..ui.size.y).contains(&y) && !text.is_empty() {
            outlined(ui, text, Vec2::new(middle, y), size * k, rgba(color, 1.0), Align::Center);
        }
        y += (size + 20.0) * k;
    }
}

/// 시작과 완주를 알린다.
fn banner(ui: &mut Ui, world: &World, players: &[usize], devices: [Option<Device>; 2], k: f32) {
    let middle = ui.size / 2.0;
    let (text, about) = match world.finished {
        Some(tick) => (format!("완주! {:.1}초", tick as f32 * DT), match world.level.floor {
                Some(_) if world.trial() => format!("떨어짐 {}  곧 처음부터 다시 한다", world.falls),
                Some(_) if world.place() == Place::Rooms => "바람이 돌아왔다  곧 정원으로 돌아간다".to_owned(),
                Some(_) if world.place() == Place::Heart => "곧 옥좌로 올라간다".to_owned(),
                Some(_) => "곧 안뜰로 돌아간다".to_owned(),
                None => "R 또는 Start로 다시".to_owned(),
            }),
        None => {
            // 둘이 할 수 있다는 것을 처음 잠깐 알려 준다.
            if players.len() == 1 && world.tick < 600 {
                // 비어 있는 쪽에 띄운다.
                let (x, align) = if players[0] == 0 { (ui.size.x - 16.0 * k, Align::Right) } else { (16.0 * k, Align::Left) };
                let at = Vec2::new(x, 16.0 * k);
                let key = if devices[0] == Some(Device::Keyboard(1)) { "Space" } else { "Enter" };
                outlined(ui, &format!("둘이 하려면 {key} 또는 패드 A"), at, 18.0 * k, rgba(CREAM, 1.0), align);
            }
            return;
        }
    };
    let size = Vec2::new(560.0, 124.0) * k;
    let at = middle - Vec2::new(size.x / 2.0, size.y);
    ui.frame(Skin::Paper, at, size, 3.0 * k, Vec4::ONE);
    title(ui, &text, at + Vec2::new(280.0, -22.0) * k, 32.0 * k, 440.0 * k, k);
    ui.text(&about, at + Vec2::new(280.0, 66.0) * k, 22.0 * k, rgba(INK, 0.92), Align::Center);
}

#[cfg(test)]
mod tests {
    use super::*;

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
                (0..=HURT).for_each(|mood| assert!(seen.insert(face(WEAPONS[weapon].bubble.element, i, mood).0)));
            }
        }
        assert_eq!((seen.len(), seen.iter().max()), (CAT, Some(&(CAT - 1))));
        for png in PICTURES {
            assert_eq!(image::load_from_memory(png).unwrap().into_rgba8().dimensions(), (384, 384));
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
