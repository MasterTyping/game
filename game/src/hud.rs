//! 화면 위에 겹쳐 그리는 것: 체력, 지도, 대화, 메뉴.

use glam::{Vec2, Vec3, Vec4};
use sim::garden::{self, DEPTH, EAST, Garden, WALLS, WEST, Ware};
use sim::rpg::{Event, Hero, STATS, WEAPONS};
use sim::story::Speaker;
use sim::{DT, World};

use crate::Device;
use crate::render::view_rects;
use crate::ui::{Align, Ui, project};

/// 머그샷. 순서는 아래 번호와 같아야 한다.
pub const PICTURES: [&[u8]; 9] = [
    include_bytes!("../assets/portraits/one.png"),
    include_bytes!("../assets/portraits/one_happy.png"),
    include_bytes!("../assets/portraits/two.png"),
    include_bytes!("../assets/portraits/two_happy.png"),
    include_bytes!("../assets/portraits/keeper.png"),
    include_bytes!("../assets/portraits/keeper_happy.png"),
    include_bytes!("../assets/portraits/shadow.png"),
    include_bytes!("../assets/portraits/cat.png"),
    include_bytes!("../assets/portraits/bird.png"),
];
const CAT: usize = 7;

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

/// 화면마다 눈과 바라보는 곳은 `Frame::views`와 같다.
pub fn draw(ui: &mut Ui, world: &World, views: &[(Vec3, Vec3)], t: f32, devices: [Option<Device>; 2], beasts: [bool; 2]) {
    let k = scale(ui);
    let players: Vec<usize> = (0..2).filter(|&i| world.players[i].is_some()).collect();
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
    for &i in &players {
        status(ui, world, i, beasts[i], k);
    }
    match &world.level.garden {
        _ if players.is_empty() => {}
        Some(garden) => map(ui, world, garden, k),
        None => progress(ui, world, k),
    }
    if world.talk.is_some() {
        talk(ui, world, k);
    } else if world.menu.is_some() {
        menu(ui, world, devices, k);
    } else {
        banner(ui, world, &players, k);
    }
}

/// 다친 적의 머리 위에 남은 체력을 보여 준다.
fn over_enemies(ui: &mut Ui, world: &World, t: f32, k: f32, spot: impl Fn(Vec3) -> Option<Vec2>) {
    for e in world.level.enemies.iter().filter(|e| e.alive) {
        let part = e.hp / sim::rpg::enemy(e.kind).0;
        if part < 1.0
            && let Some(p) = spot(e.prev_pos.lerp(e.pos, t) + Vec3::Y * 1.3)
        {
            bar(ui, p - Vec2::new(26.0, 4.0) * k, Vec2::new(52.0, 8.0) * k, part, RED);
        }
    }
}

/// 피해와 회복을 그 자리에서 떠오르는 숫자로 보여 준다.
fn notices(ui: &mut Ui, world: &World, t: f32, k: f32, spot: impl Fn(Vec3) -> Option<Vec2>) {
    for n in &world.notices {
        let (text, color, size) = match n.event {
            Event::Pop(_) => continue,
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

fn bar(ui: &mut Ui, at: Vec2, size: Vec2, part: f32, color: u32) {
    let line = size.y * 0.18;
    ui.panel(at - line, size + line * 2.0, rgba(INK, 0.75), rgba(INK, 1.0), line, size.y / 2.0 + line);
    let width = size.x * part.clamp(0.0, 1.0);
    if width > 0.0 {
        ui.rect(at, Vec2::new(width.max(size.y), size.y), rgba(color, 1.0), size.y / 2.0);
        let light = Vec2::new((width - size.y).max(0.0), size.y * 0.22);
        ui.rect(at + Vec2::new(size.y / 2.0, size.y * 0.16), light, rgba(0xffffff, 0.45), light.y / 2.0);
    }
}

/// 1P는 왼쪽 위, 2P는 오른쪽 위.
fn status(ui: &mut Ui, world: &World, i: usize, beast: bool, k: f32) {
    let hero: &Hero = &world.heroes[i];
    let size = Vec2::new(312.0, 92.0) * k;
    let x = if i == 0 { 14.0 * k } else { ui.size.x - size.x - 14.0 * k };
    let at = Vec2::new(x, 14.0 * k);
    ui.panel(at, size, rgba(CREAM, 0.88), rgba(INK, 0.9), 3.0 * k, 22.0 * k);
    let face = at + Vec2::splat(8.0 * k);
    ui.picture(if beast { CAT + i } else { i * 2 }, face, Vec2::splat(76.0 * k), 16.0 * k, Vec4::ONE);
    ui.panel(face, Vec2::splat(76.0 * k), Vec4::ZERO, rgba(COLORS[i], 1.0), 4.0 * k, 16.0 * k);

    let left = at + Vec2::new(94.0, 0.0) * k;
    ui.text(&format!("{}P", i + 1), left + Vec2::new(0.0, 8.0) * k, 20.0 * k, rgba(INK, 1.0), Align::Left);
    ui.text(&format!("Lv {}", world.party.level), left + Vec2::new(34.0, 10.0) * k, 17.0 * k, rgba(INK, 0.8), Align::Left);
    if hero.points > 0 {
        let tag = left + Vec2::new(100.0, 8.0) * k;
        ui.rect(tag, Vec2::new(108.0, 22.0) * k, rgba(GOLD, 1.0), 11.0 * k);
        ui.text(&format!("성장 점수 {}", hero.points), tag + Vec2::new(54.0, 3.0) * k, 15.0 * k, rgba(INK, 1.0), Align::Center);
    }
    // 위험할 때는 깜박인다.
    let part = hero.hp / hero.max_hp();
    let color = if part > 0.5 {
        GREEN
    } else if part > 0.25 {
        GOLD
    } else if (world.tick / 12).is_multiple_of(2) {
        RED
    } else {
        0xffa0ae
    };
    bar(ui, left + Vec2::new(2.0, 36.0) * k, Vec2::new(204.0, 17.0) * k, part, color);
    let label = format!("{:.0} / {:.0}", hero.hp.ceil(), hero.max_hp());
    outlined(ui, &label, left + Vec2::new(104.0, 36.0) * k, 14.0 * k, rgba(0xffffff, 1.0), Align::Center);
    let xp = world.party.xp as f32 / world.party.goal() as f32;
    bar(ui, left + Vec2::new(2.0, 58.0) * k, Vec2::new(204.0, 5.0) * k, xp, 0x8f6bff);
    ui.text(WEAPONS[hero.weapon].name, left + Vec2::new(0.0, 67.0) * k, 16.0 * k, rgba(INK, 1.0), Align::Left);
}

/// 가 본 방만 밝힌다. 숨은 상점은 찾기 전에는 그리지 않는다.
fn map(ui: &mut Ui, world: &World, garden: &Garden, k: f32) {
    let size = Vec2::new(360.0, 62.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, 14.0 * k);
    ui.panel(at - 8.0 * k, size + Vec2::new(16.0, 42.0) * k, rgba(INK, 0.78), rgba(CREAM, 0.9), 3.0 * k, 16.0 * k);
    let spot = |p: Vec3| {
        let part = Vec2::new((p.x - WEST) / (EAST - WEST), (p.z + DEPTH) / (2.0 * DEPTH));
        at + part.clamp(Vec2::ZERO, Vec2::ONE) * size
    };
    let dot = |ui: &mut Ui, p: Vec3, wide: f32, color: u32| {
        ui.rect(spot(p) - wide * k / 2.0, Vec2::splat(wide * k), rgba(color, 1.0), wide * k / 2.0);
    };
    let edges: Vec<f32> = [WEST].into_iter().chain(WALLS).chain([EAST]).collect();
    for (n, pair) in edges.windows(2).enumerate() {
        let (a, b) = (spot(Vec3::new(pair[0], 0.0, -DEPTH)), spot(Vec3::new(pair[1], 0.0, DEPTH)));
        let (a, wide) = (a + 1.5 * k, b - a - 3.0 * k);
        if garden.visited[n] {
            ui.rect(a, wide, rgba(if n == 0 { 0xb98a5a } else { 0x6fae58 }, 1.0), 6.0 * k);
        } else if n > 0 {
            ui.rect(a, wide, rgba(0x6d6680, 0.6), 6.0 * k);
            ui.text("?", a + Vec2::new(wide.x / 2.0, 18.0 * k), 24.0 * k, rgba(CREAM, 0.6), Align::Center);
        }
    }
    let seen = |p: &Vec3| garden.visited[garden::room(*p)];
    garden.coins.iter().filter(|p| seen(p)).for_each(|&p| dot(ui, p, 4.0, GOLD));
    let ripe = world.level.fruits.iter().filter(|f| f.ripe_at <= world.tick).map(|f| f.pos);
    ripe.filter(seen).for_each(|p| dot(ui, p, 6.0, 0xff8fa3));
    let foes = world.level.enemies.iter().filter(|e| e.alive).map(|e| e.pos);
    foes.filter(seen).for_each(|p| dot(ui, p, 7.0, 0xb3203a));
    for p in garden.key.iter().filter(|p| seen(p)) {
        dot(ui, *p, 11.0, INK);
        dot(ui, *p, 8.0, 0xfff27a);
    }
    people(ui, world, k, spot);

    let line = at + Vec2::new(4.0, 68.0) * k;
    ui.rect(line + Vec2::new(0.0, 2.0) * k, Vec2::splat(16.0 * k), rgba(GOLD, 1.0), 8.0 * k);
    ui.text(&garden.purse.to_string(), line + Vec2::new(22.0, 0.0) * k, 18.0 * k, rgba(CREAM, 1.0), Align::Left);
    let quest = if garden.key.is_none() { "출구로 가자" } else { "열쇠를 찾자" };
    ui.text(quest, line + Vec2::new(172.0, 0.0) * k, 18.0 * k, rgba(CREAM, 1.0), Align::Center);
    ui.text(&clock(world.finished.unwrap_or(world.tick)), at + Vec2::new(356.0, 68.0) * k, 18.0 * k, rgba(CREAM, 0.8), Align::Right);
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
    let (Some(garden), Some(p)) = (&world.level.garden, &world.players[i]) else { return };
    let Some(good) = garden.offer(p.pos) else { return };
    let (name, about) = match good.ware {
        Ware::Lens => ("돋보기", "숨은 발판의 윤곽이 보인다"),
        Ware::Boots => ("용수철 장화", "더 높이 뛴다"),
        Ware::Weapon(w) => (WEAPONS[w].name, WEAPONS[w].about),
    };
    let wide = Vec2::new(400.0, 84.0) * k;
    let at = at + Vec2::new((size.x - wide.x) / 2.0, size.y - wide.y - 20.0 * k);
    ui.panel(at, wide, rgba(CREAM, 0.94), rgba(INK, 1.0), 3.0 * k, 18.0 * k);
    ui.text(name, at + Vec2::new(20.0, 12.0) * k, 24.0 * k, rgba(INK, 1.0), Align::Left);
    ui.text(about, at + Vec2::new(20.0, 48.0) * k, 18.0 * k, rgba(INK, 0.8), Align::Left);
    let enough = garden.purse >= good.price;
    let price = if enough { format!("{}  {}냥", buttons(device).special, good.price) } else { format!("{}냥 모자라요", good.price - garden.purse) };
    ui.text(&price, at + Vec2::new(380.0, 14.0) * k, 20.0 * k, rgba(if enough { 0x2f9e44 } else { 0xd9303c }, 1.0), Align::Right);
}

struct Buttons {
    jump: &'static str,
    special: &'static str,
    menu: &'static str,
}

fn buttons(device: Option<Device>) -> Buttons {
    match device {
        Some(Device::Pad(_)) => Buttons { jump: "A", special: "B", menu: "Start" },
        Some(Device::Keyboard(1)) => Buttons { jump: "Enter", special: "/", menu: "Backspace" },
        _ => Buttons { jump: "Space", special: "G", menu: "Tab" },
    }
}

fn talk(ui: &mut Ui, world: &World, k: f32) {
    let Some(talk) = &world.talk else { return };
    let line = talk.line();
    let (name, picture, color) = match line.who {
        Speaker::One => ("1P", 0, COLORS[0]),
        Speaker::Two => ("2P", 2, COLORS[1]),
        Speaker::Keeper => ("모리", 4, 0x5fb56a),
        Speaker::Shadow => ("???", 6, 0x8f6bff),
    };
    let size = Vec2::new(1040.0, 196.0) * k;
    let at = Vec2::new((ui.size.x - size.x) / 2.0, ui.size.y - size.y - 24.0 * k);
    ui.panel(at, size, rgba(CREAM, 0.97), rgba(INK, 1.0), 4.0 * k, 28.0 * k);
    // 머그샷은 상자보다 조금 크게 두어 튀어나와 보인다.
    let face = at + Vec2::new(20.0, -34.0) * k;
    let wide = Vec2::splat(212.0 * k);
    ui.picture(picture + usize::from(line.happy), face, wide, 26.0 * k, Vec4::ONE);
    ui.panel(face, wide, Vec4::ZERO, rgba(color, 1.0), 6.0 * k, 26.0 * k);
    let text = at + Vec2::new(256.0, 0.0) * k;
    let tag = Vec2::new(ui.width(name, 24.0 * k) + 36.0 * k, 38.0 * k);
    ui.panel(text - Vec2::new(0.0, 19.0) * k, tag, rgba(color, 1.0), rgba(INK, 1.0), 3.0 * k, 19.0 * k);
    ui.text(name, text + Vec2::new(18.0, -14.0) * k, 24.0 * k, rgba(INK, 1.0), Align::Left);
    ui.wrapped(line.text, text + Vec2::new(4.0, 40.0) * k, 740.0 * k, 28.0 * k, rgba(INK, 1.0), talk.shown());
    if talk.typed() {
        let blink = if talk.ticks / 20 % 2 == 0 { 0.75 } else { 0.4 };
        ui.text("점프: 다음   대시: 건너뛰기", at + Vec2::new(1012.0, 160.0) * k, 17.0 * k, rgba(INK, blink), Align::Right);
    }
}

fn menu(ui: &mut Ui, world: &World, devices: [Option<Device>; 2], k: f32) {
    let Some(rows) = world.menu else { return };
    ui.rect(Vec2::ZERO, ui.size, rgba(INK, 0.55), 0.0);
    let players: Vec<usize> = (0..2).filter(|&i| world.players[i].is_some()).collect();
    let size = Vec2::new(500.0, 440.0) * k;
    let gap = 24.0 * k;
    let left = (ui.size.x - size.x * players.len() as f32 - gap * (players.len() - 1) as f32) / 2.0;
    for (n, &i) in players.iter().enumerate() {
        let hero = &world.heroes[i];
        let at = Vec2::new(left + (size.x + gap) * n as f32, (ui.size.y - size.y) / 2.0 + 30.0 * k);
        ui.panel(at, size, rgba(CREAM, 0.98), rgba(COLORS[i], 1.0), 6.0 * k, 28.0 * k);
        ui.picture(i * 2 + usize::from(hero.points > 0), at + Vec2::new(24.0, 24.0) * k, Vec2::splat(96.0 * k), 20.0 * k, Vec4::ONE);
        ui.text(&format!("{}P  레벨 {}", i + 1, world.party.level), at + Vec2::new(140.0, 28.0) * k, 28.0 * k, rgba(INK, 1.0), Align::Left);
        ui.text(&format!("성장 점수 {}", hero.points), at + Vec2::new(140.0, 64.0) * k, 20.0 * k, rgba(0xb07600, 1.0), Align::Left);
        let weapon = &WEAPONS[hero.weapon];
        let about = format!("{}: {}", weapon.name, weapon.about);
        ui.text(&about, at + Vec2::new(140.0, 94.0) * k, 16.0 * k, rgba(INK, 0.8), Align::Left);
        let row = |ui: &mut Ui, n: usize, name: &str, about: &str, value: &str| {
            let at = at + Vec2::new(20.0, 138.0 + n as f32 * 62.0) * k;
            let chosen = rows[i] == n;
            let fill = if chosen { rgba(COLORS[i], 0.45) } else { rgba(INK, 0.06) };
            ui.rect(at, Vec2::new(460.0, 54.0) * k, fill, 14.0 * k);
            ui.text(name, at + Vec2::new(16.0, 6.0) * k, 21.0 * k, rgba(INK, 1.0), Align::Left);
            ui.text(about, at + Vec2::new(16.0, 31.0) * k, 15.0 * k, rgba(INK, 0.75), Align::Left);
            ui.text(value, at + Vec2::new(444.0, 14.0) * k, 24.0 * k, rgba(INK, 1.0), Align::Right);
        };
        for (n, (stat, name, about)) in STATS.iter().enumerate() {
            row(ui, n, name, about, &format!("+{}", hero.stat(*stat)));
        }
        row(ui, STATS.len(), "체력이 저절로 줄기", "끄면 느긋하게 둘러볼 수 있다 (둘 다 적용)", if world.drain { "켬" } else { "끔" });
        let b = buttons(devices[i]);
        let help = format!("위아래: 고르기   {}: 올리기   {}: 닫기", b.jump, b.menu);
        ui.text(&help, at + Vec2::new(250.0, 400.0) * k, 16.0 * k, rgba(INK, 0.75), Align::Center);
    }
}

/// 시작과 완주를 알린다.
fn banner(ui: &mut Ui, world: &World, players: &[usize], k: f32) {
    let middle = ui.size / 2.0;
    let (title, about) = match world.finished {
        _ if players.is_empty() => ("점프를 눌러 시작".to_owned(), "Space / Enter / 패드 A".to_owned()),
        Some(tick) => (format!("완주! {:.1}초", tick as f32 * DT), "R 또는 Start로 다시".to_owned()),
        None => {
            // 둘이 할 수 있다는 것을 처음 잠깐 알려 준다.
            if players.len() == 1 && world.tick < 600 {
                let at = Vec2::new(ui.size.x - 16.0 * k, 16.0 * k);
                outlined(ui, "둘이 하려면 다른 장치에서 점프", at, 18.0 * k, rgba(CREAM, 1.0), Align::Right);
            }
            return;
        }
    };
    let size = Vec2::new(520.0, 130.0) * k;
    let at = middle - Vec2::new(size.x / 2.0, size.y);
    ui.panel(at, size, rgba(CREAM, 0.94), rgba(INK, 1.0), 4.0 * k, 28.0 * k);
    ui.text(&title, at + Vec2::new(260.0, 20.0) * k, 44.0 * k, rgba(INK, 1.0), Align::Center);
    ui.text(&about, at + Vec2::new(260.0, 84.0) * k, 22.0 * k, rgba(INK, 0.8), Align::Center);
}
