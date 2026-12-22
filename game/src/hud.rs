//! 화면 위에 겹쳐 그리는 것: 체력, 지도, 대화, 메뉴.

use glam::{Vec2, Vec3, Vec4};
use sim::boss::Boss;
use sim::castle::{DEPTH, Floor, Place};
use sim::rpg::{Element, Event, Hero, STATS, WEAPONS, Ware};
use sim::story::Speaker;
use sim::{Choice, DT, MENU, World};

use crate::Device;
use crate::render::view_rects;
use crate::settings::{STEPS, Settings};
use crate::ui::{Align, Icon, Skin, Ui, project, whole};

/// 머그샷. 순서는 아래 번호와 같아야 한다.
pub const PICTURES: [&[u8]; 19] = [
    include_bytes!("../assets/portraits/one.png"),
    include_bytes!("../assets/portraits/one_happy.png"),
    include_bytes!("../assets/portraits/two.png"),
    include_bytes!("../assets/portraits/two_happy.png"),
    include_bytes!("../assets/portraits/keeper.png"),
    include_bytes!("../assets/portraits/keeper_happy.png"),
    include_bytes!("../assets/portraits/shadow.png"),
    include_bytes!("../assets/portraits/cat.png"),
    include_bytes!("../assets/portraits/bird.png"),
    include_bytes!("../assets/portraits/one_hurt.png"),
    include_bytes!("../assets/portraits/two_hurt.png"),
    include_bytes!("../assets/portraits/palang.png"),
    include_bytes!("../assets/portraits/palang_happy.png"),
    include_bytes!("../assets/portraits/toad.png"),
    include_bytes!("../assets/portraits/toad_happy.png"),
    include_bytes!("../assets/portraits/queen.png"),
    include_bytes!("../assets/portraits/queen_happy.png"),
    include_bytes!("../assets/portraits/cloud.png"),
    include_bytes!("../assets/portraits/cloud_happy.png"),
];
pub const CAT: usize = 7;
const HURT: usize = 9;

// shortcut: 제목이 정해지지 않아 임시로 붙였다, 정하면 저장 폴더 이름과 함께 바꾼다
pub const TITLE: &str = "바람의 성";
const COLORS: [u32; 2] = [0xffb52e, 0x4fc3ff];
const INK: u32 = 0x2b2438;
const CREAM: u32 = 0xfff8ea;
const GOLD: u32 = 0xffc928;
const RED: u32 = 0xf0405a;
const GREEN: u32 = 0x46c56a;

fn rgba(rgb: u32, alpha: f32) -> Vec4 {
    Vec3::from([16, 8, 0].map(|shift| (rgb >> shift & 255) as f32 / 255.0)).extend(alpha)
}

/// 1280×720을 기준으로 한 크기에 곱할 값.
fn scale(ui: &Ui) -> f32 {
    (ui.size.x / 1280.0).min(ui.size.y / 720.0).max(0.5)
}

/// 도트 `n`픽셀짜리 틀의 테두리 폭. `Ui`가 도트를 정수배로 그리므로 같은 규칙으로 맞춘다.
fn dots(n: f32, scale: f32) -> f32 {
    n * whole(scale)
}

/// 나무 틀에 넣은 머그샷. `at`과 `size`는 그림의 자리이고 틀은 그 바깥에 두른다.
fn portrait(ui: &mut Ui, picture: usize, at: Vec2, size: f32, art: f32) {
    let edge = dots(6.0, art);
    ui.picture(picture, at, Vec2::splat(size), 0.0, Vec4::ONE);
    ui.frame(Skin::Slot, at.round() - edge, Vec2::splat(size.round() + edge * 2.0), art, Vec4::ONE);
}

/// 규칙이 모르는 것 가운데 화면에 필요한 것.
pub struct Screen<'a> {
    /// 이어 할 기록이 있는지.
    pub saved: bool,
    pub settings: &'a Settings,
    /// 시작 화면에서도 흐르는 초.
    pub clock: f32,
}

/// 화면마다 눈과 바라보는 곳은 `Frame::views`와 같다.
pub fn draw(ui: &mut Ui, world: &World, views: &[(Vec3, Vec3)], t: f32, devices: [Option<Device>; 2], beasts: [bool; 2], app: Screen) {
    let k = scale(ui);
    let players: Vec<usize> = (0..2).filter(|&i| world.players[i].is_some()).collect();
    let hidden = world.finished.is_some() && world.place() == Place::Heart && world.talk.is_none();
    for (n, (&(eye, target), (at, size))) in views.iter().zip(view_rects(ui.size, views.len())).enumerate() {
        let spot = |point| project(eye, target, at, size, point);
        let inside = |p: &Vec2| (at.x..at.x + size.x).contains(&p.x) && (at.y..at.y + size.y).contains(&p.y);
        over_enemies(ui, world, t, k, |p| spot(p).filter(inside));
        notices(ui, world, t, k, |p| spot(p).filter(inside));
        if let Some(&i) = players.get(n)
            && world.talk.is_none()
            && world.menu.is_none()
        {
            offer(ui, world, i, devices[i], at, size, k);
        }
    }
    if views.len() == 2 {
        let middle = Vec2::new(ui.size.x / 2.0 - 2.0 * k, 0.0);
        ui.rect(middle, Vec2::new(4.0 * k, ui.size.y), rgba(INK, 1.0), 0.0);
    }
    for &i in players.iter().filter(|_| !hidden) {
        status(ui, world, i, beasts[i], devices[i], k);
    }
    match &world.level.floor {
        _ if players.is_empty() || hidden => {}
        Some(floor) => {
            map(ui, world, floor, k);
            if let Some(boss) = floor.fighting().filter(|_| world.menu.is_none() && world.talk.is_none()) {
                rival(ui, world, boss, k);
            }
        }
        None => progress(ui, world, k),
    }
    if world.talk.is_some() {
        talk(ui, world, devices, k);
    } else if world.menu.is_some() {
        menu(ui, world, devices, app.settings, k);
    } else if players.is_empty() {
        opening(ui, app.saved, world.sure[0], app.clock, k);
    } else if let Some(time) = world.finished.filter(|_| world.place() == Place::Heart) {
        credits(ui, world, world.since(time), k);
    } else {
        banner(ui, world, &players, devices, k);
    }
}

/// 다친 적의 머리 위에 남은 체력을 보여 준다.
fn over_enemies(ui: &mut Ui, world: &World, t: f32, k: f32, spot: impl Fn(Vec3) -> Option<Vec2>) {
    for e in world.level.enemies.iter().filter(|e| e.alive) {
        let part = e.hp / sim::rpg::enemy(e.kind).0;
        if part < 1.0
            && let Some(p) = spot(e.prev_pos.lerp(e.pos, t) + Vec3::Y * 1.3)
        {
            ui.gauge(p - Vec2::new(32.0, 6.0) * k, Vec2::new(64.0, 12.0) * k, part, rgba(RED, 1.0), 2.0 * k);
        }
    }
}

/// 피해와 회복을 그 자리에서 떠오르는 숫자로 보여 준다.
fn notices(ui: &mut Ui, world: &World, t: f32, k: f32, spot: impl Fn(Vec3) -> Option<Vec2>) {
    for n in &world.notices {
        let (text, color, size) = match n.event {
            Event::Pop(_) | Event::Pick | Event::Fanfare => continue,
            Event::Bought => ("고마워요!".into(), CREAM, 26.0),
            Event::Weak(d) => (format!("약점! {d:.0}"), GOLD, 32.0),
            Event::Damage(d) => (format!("{d:.0}"), CREAM, 24.0),
            Event::Hurt(d) => (format!("-{d:.0}"), RED, 28.0),
            Event::Heal(h) => (format!("+{h:.0}"), GREEN, 28.0),
            Event::LevelUp => ("레벨 업!".into(), GOLD, 34.0),
            Event::Saved => ("여기에 저장했다".into(), CREAM, 26.0),
        };
        let age = (world.tick - n.tick) as f32 + t;
        let part = age / sim::NOTICE_TICKS as f32;
        let Some(p) = spot(n.pos + Vec3::Y * (1.2 + part * 1.4)) else { continue };
        outlined(ui, &text, p, size * k, rgba(color, (2.0 - part * 2.0).min(1.0)), Align::Center);
    }
}

/// 밝은 배경 위에서도 읽히게 어두운 테두리를 두른다.
fn outlined(ui: &mut Ui, text: &str, at: Vec2, size: f32, color: Vec4, align: Align) -> f32 {
    let far = size * 0.06;
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        ui.text(text, at + Vec2::new(x, y) * far, size, rgba(INK, color.w), align);
    }
    ui.text(text, at, size, color, align)
}

/// 1P는 왼쪽 위, 2P는 오른쪽 위.
fn status(ui: &mut Ui, world: &World, i: usize, beast: bool, device: Option<Device>, k: f32) {
    let hero: &Hero = &world.heroes[i];
    let art = 2.0 * k;
    let size = Vec2::new(356.0, 112.0) * k;
    let x = if i == 0 { 12.0 * k } else { ui.size.x - size.x - 12.0 * k };
    let at = Vec2::new(x, 12.0 * k);
    ui.frame(Skin::Wood, at, size, art, Vec4::ONE);
    let part = hero.hp / hero.max_hp();
    let picture = if beast {
        CAT + i
    } else if part <= 0.25 {
        HURT + i
    } else {
        i * 2
    };
    portrait(ui, picture, at + 18.0 * k, 76.0 * k, art);

    let left = at + Vec2::new(116.0, 0.0) * k;
    let cream = rgba(CREAM, 1.0);
    ui.text(&format!("{}P", i + 1), left + Vec2::new(0.0, 15.0) * k, 21.0 * k, rgba(COLORS[i], 1.0), Align::Left);
    ui.text(&format!("Lv {}", world.party.level), left + Vec2::new(36.0, 17.0) * k, 18.0 * k, cream, Align::Left);
    if hero.points > 0 {
        ui.icon(Icon::Star, left + Vec2::new(96.0, 10.0) * k, dots(16.0, art), Vec4::ONE);
        ui.text(&format!("성장 {}", hero.points), left + Vec2::new(130.0, 17.0) * k, 18.0 * k, rgba(GOLD, 1.0), Align::Left);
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
    ui.text(WEAPONS[hero.weapon].name, left + Vec2::new(36.0, 77.0) * k, 18.0 * k, cream, Align::Left);
    if world.party.weapons.len() > 1 {
        ui.text(&format!("{} 교체", buttons(device).swap), left + Vec2::new(220.0, 77.0) * k, 16.0 * k, rgba(GOLD, 1.0), Align::Right);
    }
}

fn wand(weapon: usize) -> Icon {
    [
        Icon::WandPlain,
        Icon::WandFan,
        Icon::WandGiant,
        Icon::WandHopper,
        Icon::WandStar,
        Icon::WandGust,
        Icon::WandMagnet,
        Icon::WandRoot,
    ][weapon]
}

/// 가 본 방만 밝힌다. 숨은 상점은 찾기 전에는 그리지 않는다.
fn map(ui: &mut Ui, world: &World, floor: &Floor, k: f32) {
    let size = Vec2::new(360.0, 62.0) * k;
    let art = 2.0 * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, 28.0 * k);
    ui.frame(Skin::Wood, at - 16.0 * k, size + Vec2::new(32.0, 68.0) * k, art, Vec4::ONE);
    // 작은 그림은 도트 하나를 화면 픽셀 하나로 그려 자리를 덜 차지하게 한다.
    let small = dots(16.0, k);
    let spot = |p: Vec3| {
        let part = Vec2::new((p.x - floor.west()) / (floor.east() - floor.west()), (p.z + DEPTH) / (2.0 * DEPTH));
        at + part.clamp(Vec2::ZERO, Vec2::ONE) * size
    };
    let dot = |ui: &mut Ui, p: Vec3, wide: f32, color: u32| {
        ui.rect(spot(p) - wide * k / 2.0, Vec2::splat(wide * k), rgba(color, 1.0), wide * k / 2.0);
    };
    let ground = match floor.place {
        Place::Hub | Place::Garden => 0x6fae58,
        Place::Clock => 0xc98f4e,
        Place::Crystal => 0x5fb5a8,
        Place::Heart => 0x7a6aa8,
    };
    // 상점은 찾기 전까지 지도에 그리지 않는다.
    for (n, pair) in floor.edges.windows(2).enumerate() {
        let (a, b) = (spot(Vec3::new(pair[0], 0.0, -DEPTH)), spot(Vec3::new(pair[1], 0.0, DEPTH)));
        let (a, wide) = (a + 1.5 * k, b - a - 3.0 * k);
        if floor.visited[n] {
            ui.rect(a, wide, rgba(if floor.rest == Some(n) { 0xb98a5a } else { ground }, 1.0), 6.0 * k);
        } else if floor.rest != Some(n) {
            ui.rect(a, wide, rgba(0x6d6680, 0.6), 6.0 * k);
            ui.text("?", a + Vec2::new(wide.x / 2.0, 18.0 * k), 24.0 * k, rgba(CREAM, 0.6), Align::Center);
        }
    }
    let seen = |p: &Vec3| floor.visited[floor.room(*p)];
    floor.coins.iter().filter(|p| seen(p)).for_each(|&p| dot(ui, p, 4.0, GOLD));
    let ripe = world.level.fruits.iter().filter(|f| f.ripe_at <= world.tick).map(|f| f.pos);
    let foes = world.level.enemies.iter().filter(|e| e.alive).map(|e| e.pos);
    let mark = |ui: &mut Ui, icon: Icon, p: Vec3, tint: Vec4| ui.icon(icon, spot(p) - small / 2.0, small, tint);
    if let Some(good) = floor.goods.get(1).filter(|g| seen(&g.pos)) {
        mark(ui, Icon::Home, good.pos, Vec4::ONE);
    }
    let exit = world.level.at(world.level.length() - 1.0);
    if floor.place != Place::Hub && seen(&exit) {
        mark(ui, Icon::Door, exit, Vec4::ONE);
    }
    for door in &floor.doors {
        let tint = if door.to.open(&world.party) { Vec4::ONE } else { Vec4::new(0.5, 0.5, 0.5, 0.8) };
        mark(ui, if world.party.cleared.contains(&door.to) { Icon::Star } else { Icon::Door }, door.pos, tint);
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
    ui.text(&world.party.purse.to_string(), line + Vec2::new(36.0, 0.0) * k, 18.0 * k, rgba(CREAM, 1.0), Align::Left);
    let quest = match &floor.boss {
        _ if floor.key.is_some() => "열쇠를 찾자",
        Some(b) if b.hp > 0.0 && !b.awake => "오른쪽 끝으로 가자",
        Some(b) if b.hp > 0.0 => "보스를 이기자",
        Some(_) => "출구로 가자",
        None => floor.place.name(),
    };
    ui.text(quest, line + Vec2::new(180.0, 0.0) * k, 18.0 * k, rgba(CREAM, 1.0), Align::Center);
    ui.text(&clock(world.time()), at + Vec2::new(358.0, 74.0) * k, 18.0 * k, rgba(CREAM, 0.8), Align::Right);
}

/// 보스의 이름, 체력, 약점.
fn rival(ui: &mut Ui, world: &World, boss: &Boss, k: f32) {
    let size = Vec2::new(560.0, 26.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, ui.size.y - 40.0 * k);
    ui.gauge(at, size, boss.hp / boss.max, rgba(if boss.shield > 0 { 0xb9a8e0 } else { RED }, 1.0), 2.0 * k);
    // 막대 위에 따로 두면 아래쪽에 선 사람을 가린다.
    outlined(ui, boss.name(), at + Vec2::new(size.x / 2.0, 4.0 * k), 18.0 * k, rgba(CREAM, 1.0), Align::Center);
    // 아직 없는 바람을 알려 주면 찾아 헤맨다.
    if !world.party.weapons.iter().any(|&w| WEAPONS[w].bubble.element == Some(boss.weakness())) {
        return;
    }
    let weak = match boss.weakness() {
        Element::Gust => "돌풍",
        Element::Magnet => "자석",
        Element::Root => "뿌리",
    };
    outlined(ui, &format!("약점 {weak}"), at + Vec2::new(size.x + 14.0 * k, 4.0 * k), 17.0 * k, rgba(CREAM, 1.0), Align::Left);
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

/// 상점 물건 앞에 서면 무엇인지 알려 준다.
fn offer(ui: &mut Ui, world: &World, i: usize, device: Option<Device>, at: Vec2, size: Vec2, k: f32) {
    let (Some(floor), Some(p)) = (&world.level.floor, &world.players[i]) else { return };
    if let Some(door) = floor.door(p.pos) {
        let open = door.to.open(&world.party);
        let about = if !open {
            "세 층의 바람을 모두 되찾아야 열린다"
        } else if world.solo() {
            "안으로 들어간다"
        } else {
            "둘이 함께 들어간다"
        };
        let call = if open { format!("{}  들어가기", buttons(device).special) } else { "잠겨 있다".into() };
        card(ui, door.to.name(), about, &call, open, at, size, k);
        return;
    }
    let Some(good) = floor.offer(p.pos, &world.party) else { return };
    let (name, about) = match good.ware {
        Ware::Lens => ("돋보기", "숨은 발판의 윤곽이 보인다"),
        Ware::Boots => ("용수철 장화", "더 높이 뛴다"),
        Ware::Basket => ("과일 바구니", "과일이 1.5배로 회복시킨다"),
        Ware::Cake => ("힘나는 케이크", "둘 다 성장 점수를 하나 얻는다"),
        Ware::Weapon(w) => (WEAPONS[w].name, WEAPONS[w].about),
    };
    let enough = world.party.purse >= good.price;
    let price = if enough { format!("{}  {}냥", buttons(device).special, good.price) } else { format!("{}냥 모자라요", good.price - world.party.purse) };
    card(ui, name, about, &price, enough, at, size, k);
}

/// 화면 아래에 뜨는 안내. `at`과 `size`는 그 사람의 화면이다.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut Ui, name: &str, about: &str, call: &str, good: bool, at: Vec2, size: Vec2, k: f32) {
    let wide = Vec2::new(460.0, 104.0) * k;
    let at = at + Vec2::new((size.x - wide.x) / 2.0, size.y - wide.y - 20.0 * k);
    ui.frame(Skin::Paper, at, wide, 2.0 * k, Vec4::ONE);
    ui.text(name, at + Vec2::new(28.0, 22.0) * k, 24.0 * k, rgba(INK, 1.0), Align::Left);
    ui.text(about, at + Vec2::new(28.0, 58.0) * k, 18.0 * k, rgba(INK, 0.8), Align::Left);
    ui.text(call, at + Vec2::new(432.0, 24.0) * k, 20.0 * k, rgba(if good { 0x2f9e44 } else { 0xd9303c }, 1.0), Align::Right);
}

struct Buttons {
    jump: &'static str,
    special: &'static str,
    dash: &'static str,
    swap: &'static str,
    menu: &'static str,
}

fn buttons(device: Option<Device>) -> Buttons {
    match device {
        Some(Device::Pad(_)) => Buttons { jump: "A", special: "B", dash: "RB", swap: "Y", menu: "Start" },
        Some(Device::Keyboard(1)) => Buttons { jump: "Enter", special: "/", dash: ",", swap: ";", menu: "Backspace" },
        _ => Buttons { jump: "Space", special: "G", dash: "E", swap: "Q", menu: "Tab" },
    }
}

/// 리본에 얹은 제목. `at`은 리본 위쪽 가운데다.
fn title(ui: &mut Ui, text: &str, at: Vec2, size: f32, least: f32, k: f32) {
    let wide = (ui.width(text, size) + dots(64.0, 2.0 * k)).max(least);
    ui.ribbon(at - Vec2::X * wide / 2.0, wide, 2.0 * k);
    let middle = at + Vec2::Y * (dots(15.0, 2.0 * k) - size * 0.55);
    outlined(ui, text, middle, size, rgba(CREAM, 1.0), Align::Center);
}

fn talk(ui: &mut Ui, world: &World, devices: [Option<Device>; 2], k: f32) {
    let Some(talk) = &world.talk else { return };
    let line = talk.line();
    let (name, picture) = match line.who {
        Speaker::One => ("1P", 0),
        Speaker::Two => ("2P", 2),
        Speaker::Keeper => ("모리", 4),
        Speaker::Shadow => ("???", 6),
        Speaker::Boss(Place::Garden) => ("팔랑", 11),
        Speaker::Boss(Place::Clock) => ("째깍", 13),
        Speaker::Boss(Place::Crystal) => ("반짝", 15),
        // 이기기 전에는 두건 속을 보여 주지 않는다.
        Speaker::Boss(_) if world.level.floor.as_ref().and_then(|f| f.boss.as_ref()).is_some_and(|b| b.hp > 0.0) => ("바람 도둑", 6),
        Speaker::Boss(_) => ("바람 도둑", 17),
    };
    let size = Vec2::new(1040.0, 196.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, ui.size.y - size.y - 24.0 * k);
    ui.frame(Skin::Paper, at, size, 3.0 * k, Vec4::ONE);
    // 머그샷은 상자보다 조금 크게 두어 튀어나와 보인다.
    portrait(ui, picture + usize::from(line.happy && picture != 6), at + Vec2::new(38.0, -38.0) * k, 192.0 * k, 3.0 * k);
    let text = at + Vec2::new(256.0, 0.0) * k;
    title(ui, name, text + Vec2::new(90.0, -34.0) * k, 24.0 * k, 180.0 * k, k);
    ui.wrapped(line.text, text + Vec2::new(8.0, 44.0) * k, 730.0 * k, 28.0 * k, rgba(INK, 1.0), talk.shown());
    if talk.typed() {
        let blink = if talk.ticks / 20 % 2 == 0 { 0.75 } else { 0.4 };
        ui.icon(Icon::Arrow, at + Vec2::new(968.0, 106.0 - blink * 16.0) * k, dots(16.0, 2.0 * k), Vec4::ONE);
        let b = buttons(devices[usize::from(world.players[0].is_none())]);
        let help = format!("{}: 다음   {}: 건너뛰기", b.jump, b.dash);
        ui.text(&help, at + Vec2::new(1000.0, 150.0) * k, 17.0 * k, rgba(INK, blink), Align::Right);
    }
}

fn menu(ui: &mut Ui, world: &World, devices: [Option<Device>; 2], settings: &Settings, k: f32) {
    let Some(rows) = world.menu else { return };
    ui.rect(Vec2::ZERO, ui.size, rgba(INK, 0.55), 0.0);
    let players: Vec<usize> = (0..2).filter(|&i| world.players[i].is_some()).collect();
    let size = Vec2::new(540.0, 640.0) * k;
    let gap = 24.0 * k;
    let left = (ui.size.x - size.x * players.len() as f32 - gap * (players.len() - 1) as f32) / 2.0;
    for (n, &i) in players.iter().enumerate() {
        let hero = &world.heroes[i];
        let at = Vec2::new(left + (size.x + gap) * n as f32, (ui.size.y - size.y) / 2.0);
        ui.frame(Skin::Paper, at, size, 3.0 * k, Vec4::ONE);
        portrait(ui, i * 2 + usize::from(hero.points > 0), at + Vec2::new(38.0, 38.0) * k, 80.0 * k, 2.0 * k);
        ui.text(&format!("{}P  레벨 {}", i + 1, world.party.level), at + Vec2::new(142.0, 30.0) * k, 28.0 * k, rgba(INK, 1.0), Align::Left);
        ui.text(&format!("성장 점수 {}", hero.points), at + Vec2::new(142.0, 66.0) * k, 20.0 * k, rgba(0xb07600, 1.0), Align::Left);
        let weapon = &WEAPONS[hero.weapon];
        let about = format!("{}: {}", weapon.name, weapon.about);
        ui.text(&about, at + Vec2::new(142.0, 97.0) * k, 16.0 * k, rgba(INK, 0.8), Align::Left);
        for (n, &choice) in MENU.iter().enumerate() {
            let at = at + Vec2::new(36.0, 142.0 + n as f32 * 46.0) * k;
            let (icon, name, value) = row(world, settings, i, choice);
            let idle = choice == Choice::Home && !world.can_go_home();
            let ink = rgba(INK, if idle { 0.4 } else { 1.0 });
            ui.frame(if rows[i] == n { Skin::Chosen } else { Skin::Plate }, at, Vec2::new(468.0, 42.0) * k, 2.0 * k, Vec4::ONE);
            ui.icon(icon, at + Vec2::new(14.0, 5.0) * k, dots(16.0, 2.0 * k), Vec4::ONE.with_w(ink.w));
            ui.text(name, at + Vec2::new(58.0, 10.0) * k, 20.0 * k, ink, Align::Left);
            ui.text(&value, at + Vec2::new(450.0, 10.0) * k, 20.0 * k, ink, Align::Right);
        }
        // 고른 줄의 설명만 보여 주어 글이 많아 보이지 않게 한다.
        let about = match MENU[rows[i]] {
            Choice::Home if !world.can_go_home() => "안뜰에 가 본 뒤부터 쓸 수 있다",
            Choice::Home if world.sure[i] => "한 번 더 누르면 돌아간다. 이 층에서 한 일은 사라진다",
            Choice::Quit if world.sure[i] => "한 번 더 누르면 저장하고 끝낸다",
            Choice::Stat(stat) => STATS[stat as usize].2,
            Choice::Drain => "끄면 느긋하게 둘러볼 수 있다 (둘 다 적용)",
            Choice::Music | Choice::Effects => "왼쪽과 오른쪽으로 조절한다",
            Choice::Screen => "창과 전체 화면을 바꾼다",
            Choice::Home => "층을 그만두고 다른 층을 고른다",
            Choice::Quit => "지금까지 한 일을 저장하고 끝낸다",
        };
        ui.text(about, at + Vec2::new(270.0, 562.0) * k, 17.0 * k, rgba(0x9a4b12, 1.0), Align::Center);
        let b = buttons(devices[i]);
        let leave = match devices[i] {
            _ if i == 0 => "",
            Some(Device::Pad(_)) => "   Select: 나가기",
            _ => "   Delete: 나가기",
        };
        let help = match devices[i] {
            None => "연결이 끊겼다. 패드 A나 키보드 점프를 누르면 이어서 한다".to_owned(),
            _ => format!("위아래: 고르기   {}: 누르기   {}: 닫기{leave}", b.jump, b.menu),
        };
        ui.text(&help, at + Vec2::new(270.0, 590.0) * k, 16.0 * k, rgba(INK, 0.75), Align::Center);
    }
}

fn row(world: &World, settings: &Settings, i: usize, choice: Choice) -> (Icon, &'static str, String) {
    let on = |on: bool| if on { "켬" } else { "끔" }.to_owned();
    let level = |v: i32| if v == 0 { "끔".to_owned() } else { format!("{v} / {STEPS}") };
    match choice {
        Choice::Stat(stat) => {
            let icon = [Icon::Power, Icon::Vigor, Icon::Breath][stat as usize];
            (icon, STATS[stat as usize].1, format!("+{}", world.heroes[i].stat(stat)))
        }
        Choice::Drain => (Icon::Clock, "체력이 저절로 줄기", on(world.drain)),
        Choice::Music => (Icon::Sound, "음악", level(settings.music)),
        Choice::Effects => (Icon::Gear, "효과음", level(settings.effects)),
        Choice::Screen => (Icon::Screen, "전체 화면", on(settings.full)),
        Choice::Home => (Icon::Home, "안뜰로 돌아가기", String::new()),
        Choice::Quit => (Icon::Exit, "저장하고 끝내기", String::new()),
    }
}

/// 게임 이름과 시작하는 방법.
fn opening(ui: &mut Ui, saved: bool, sure: bool, time: f32, k: f32) {
    let middle = ui.size.x / 2.0;
    ui.rect(Vec2::ZERO, ui.size, rgba(INK, 0.22), 0.0);
    // 글자마다 다르게 떠다니는 큰 제목
    let letters: Vec<char> = TITLE.chars().collect();
    let size = 112.0 * k;
    let wide = ui.width(TITLE, size);
    let mut x = middle - wide / 2.0;
    for (n, c) in letters.iter().enumerate() {
        let letter = c.to_string();
        let lift = (time * 1.8 + n as f32 * 0.8).sin() * 7.0 * k;
        let color = [GOLD, 0xff9f6a, 0x8fe3ff, 0xa6e86a][n % 4];
        let at = Vec2::new(x, 118.0 * k + lift);
        ui.text(&letter, at + Vec2::splat(6.0 * k), size, rgba(INK, 0.5), Align::Left);
        x += outlined(ui, &letter, at, size, rgba(color, 1.0), Align::Left);
    }
    title(ui, "비눗방울과 두 아이의 모험", Vec2::new(middle, 262.0 * k), 24.0 * k, 420.0 * k, k);
    let size = Vec2::new(620.0, 190.0) * k;
    let at = Vec2::new(middle - size.x / 2.0, 430.0 * k);
    ui.frame(Skin::Paper, at, size, 3.0 * k, Vec4::ONE);
    let blink = 0.65 + (time * 4.0).sin() * 0.35;
    let start = if saved { "점프를 눌러 이어하기" } else { "점프를 눌러 시작" };
    ui.text(start, at + Vec2::new(310.0, 34.0) * k, 34.0 * k, rgba(INK, blink), Align::Center);
    ui.text("1P Space   2P Enter   패드 A", at + Vec2::new(310.0, 84.0) * k, 20.0 * k, rgba(INK, 0.85), Align::Center);
    ui.text("혼자서도 되고, 언제든 둘이 할 수 있다", at + Vec2::new(310.0, 112.0) * k, 17.0 * k, rgba(INK, 0.7), Align::Center);
    let other = if sure { "한 번 더 누르면 지금까지의 기록을 치우고 처음부터 한다" } else if saved { "N / 패드 Y: 새로 시작   Esc: 끝내기" } else { "Esc: 끝내기" };
    ui.text(other, at + Vec2::new(310.0, 142.0) * k, 17.0 * k, rgba(0x9a4b12, 1.0), Align::Center);
}

/// 마지막 층을 깬 뒤 올라가는 이름들.
fn credits(ui: &mut Ui, world: &World, seconds: f32, k: f32) {
    ui.rect(Vec2::ZERO, ui.size, rgba(INK, (seconds * 0.4).min(0.72)), 0.0);
    let middle = ui.size.x / 2.0;
    let time = format!("걸린 시간 {}   레벨 {}   기절 {}번", clock(world.tick - (seconds / DT).round() as u32), world.party.level, world.faints);
    let lines: [(&str, f32, u32); 17] = [
        (TITLE, 72.0, GOLD),
        ("바람이 성으로 돌아왔다", 28.0, CREAM),
        (&time, 22.0, CREAM),
        ("", 40.0, CREAM),
        ("모형과 동작", 22.0, GOLD),
        ("LapaModels   Kilutica 3d   Quaternius", 24.0, CREAM),
        ("", 24.0, CREAM),
        ("화면 틀의 바탕", 22.0, GOLD),
        ("Kenney", 24.0, CREAM),
        ("", 24.0, CREAM),
        ("글꼴", 22.0, GOLD),
        ("나눔스퀘어라운드", 24.0, CREAM),
        ("", 24.0, CREAM),
        ("그리고", 22.0, GOLD),
        ("이 게임을 끝까지 놀아 준 두 사람을 위해", 24.0, CREAM),
        ("", 60.0, CREAM),
        ("고마워요!", 56.0, GOLD),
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
                Some(_) => "곧 안뜰로 돌아간다".to_owned(),
                None => "R 또는 Start로 다시".to_owned(),
            }),
        None => {
            // 둘이 할 수 있다는 것을 처음 잠깐 알려 준다.
            if players.len() == 1 && world.tick < 600 {
                let at = Vec2::new(ui.size.x - 16.0 * k, 16.0 * k);
                let key = if devices[0] == Some(Device::Keyboard(1)) { "Space" } else { "Enter" };
                outlined(ui, &format!("둘이 하려면 {key} 또는 패드 A"), at, 18.0 * k, rgba(CREAM, 1.0), Align::Right);
            }
            return;
        }
    };
    let size = Vec2::new(560.0, 124.0) * k;
    let at = middle - Vec2::new(size.x / 2.0, size.y);
    ui.frame(Skin::Paper, at, size, 3.0 * k, Vec4::ONE);
    title(ui, &text, at + Vec2::new(280.0, -22.0) * k, 32.0 * k, 440.0 * k, k);
    ui.text(&about, at + Vec2::new(280.0, 66.0) * k, 22.0 * k, rgba(INK, 0.8), Align::Center);
}
