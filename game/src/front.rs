//! 시작 화면의 메뉴. 시작하기 전에 소리와 그래픽을 바꾼다.

use glam::{Vec2, Vec4};
use sim::Choice;

use crate::hud::{CREAM, GOLD, INK, RED, TITLE, dots, outlined, rgba, setting, title};
use crate::settings::{DETAILS, Knob, Settings};
use crate::title::{COLUMN, beside, fit};
use crate::ui::{Align, Icon, Skin, Ui};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Main,
    Common,
    Graphics,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    Start,
    /// 저장한 것을 치우고 처음부터 한다.
    Over,
    Open(Page),
    Set(Choice),
    Turn(Knob),
    Back,
    Quit,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Yes,
    Back,
}

/// 메뉴가 게임에 시키는 일.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wish {
    Start,
    Over,
    Set(Choice, i32),
    Turn(Knob, i32),
    Quit,
}

pub struct Menu {
    pub page: Page,
    row: usize,
}

impl Menu {
    pub fn new(page: Page) -> Self {
        Self { page, row: 0 }
    }

    fn rows(&self, saved: bool) -> Vec<Row> {
        match self.page {
            Page::Main => [Row::Start, Row::Over, Row::Open(Page::Common), Row::Open(Page::Graphics), Row::Quit].into_iter().filter(|r| saved || *r != Row::Over).collect(),
            Page::Common => vec![Row::Set(Choice::Music), Row::Set(Choice::Effects), Row::Set(Choice::Calm), Row::Back],
            Page::Graphics => {
                let knobs = [Knob::Detail, Knob::Shadow, Knob::Smooth, Knob::Glow, Knob::Shade, Knob::Sync].map(Row::Turn);
                [Row::Set(Choice::Screen)].into_iter().chain(knobs).chain([Row::Back]).collect()
            }
        }
    }

    pub fn press(&mut self, key: Key, saved: bool) -> Option<Wish> {
        let rows = self.rows(saved);
        let step = match key {
            Key::Up | Key::Down => {
                let way = if key == Key::Up { rows.len() - 1 } else { 1 };
                self.row = (self.row + way) % rows.len();
                return None;
            }
            Key::Back if self.page == Page::Main => return Some(Wish::Quit),
            Key::Back => {
                self.close(saved);
                return None;
            }
            Key::Left => -1,
            Key::Right | Key::Yes => 1,
        };
        match rows[self.row] {
            Row::Set(choice) => return Some(Wish::Set(choice, step)),
            Row::Turn(knob) => return Some(Wish::Turn(knob, step)),
            _ if key != Key::Yes => {}
            Row::Start => return Some(Wish::Start),
            Row::Over => return Some(Wish::Over),
            Row::Quit => return Some(Wish::Quit),
            Row::Open(page) => *self = Self::new(page),
            Row::Back => self.close(saved),
        }
        None
    }

    /// 들어왔던 줄로 돌아간다.
    fn close(&mut self, saved: bool) {
        let from = Row::Open(self.page);
        self.page = Page::Main;
        self.row = self.rows(saved).iter().position(|r| *r == from).unwrap_or(0);
    }
}

/// 아이콘과 이름, 지금 값, 골랐을 때 보이는 설명.
fn about(row: Row, settings: &Settings, saved: bool, sure: bool) -> (Icon, &'static str, String, &'static str) {
    let none = String::new;
    let on = |on: bool| if on { "켬" } else { "끔" }.to_owned();
    let g = &settings.graphics;
    match row {
        Row::Start => (Icon::Door, if saved { "이어하기" } else { "시작" }, none(), "혼자서도 되고, 언제든 둘이 할 수 있다"),
        Row::Over => (Icon::Flag, "새로 시작", none(), if sure { "한 번 더 누르면 지금까지의 기록을 치운다" } else { "처음부터 다시 한다" }),
        Row::Open(Page::Graphics) => (Icon::Screen, "그래픽", none(), "화면의 품질과 빠르기를 고른다"),
        Row::Open(_) => (Icon::Gear, "설정", none(), "소리 크기와 화면의 흔들림을 고른다"),
        Row::Quit => (Icon::Exit, "끝내기", none(), "게임을 닫는다"),
        Row::Back => (Icon::Home, "뒤로", none(), "바꾼 것은 바로 저장된다"),
        Row::Set(choice) => {
            let (icon, name, value) = setting(settings, choice);
            let text = match choice {
                Choice::Screen => "창과 전체 화면을 바꾼다",
                Choice::Calm => "시점을 바꾸지 않고 되도록 뒤에서 따라간다",
                _ => "왼쪽과 오른쪽으로 조절한다",
            };
            (icon, name, value, text)
        }
        Row::Turn(Knob::Detail) => (Icon::Gear, "3D 해상도", format!("{}%", DETAILS[g.detail as usize]), "낮추면 가장 크게 빨라진다"),
        Row::Turn(Knob::Shadow) => (Icon::Gear, "그림자", ["끔", "낮음", "보통", "높음"][g.shadow as usize].to_owned(), "높일수록 그림자의 가장자리가 또렷하다"),
        Row::Turn(Knob::Smooth) => (Icon::Gear, "계단 현상 줄이기", on(g.smooth), "물체의 가장자리를 매끄럽게 한다"),
        Row::Turn(Knob::Glow) => (Icon::Gear, "빛 번짐", on(g.glow), "밝은 빛이 둘레로 번진다"),
        Row::Turn(Knob::Shade) => (Icon::Gear, "구석 그늘", on(g.shade), "틈과 물체의 발치를 어둡게 한다"),
        Row::Turn(Knob::Sync) => (Icon::Gear, "수직 동기화", on(g.sync), "끄면 빨라지지만 화면이 찢어져 보일 수 있다"),
    }
}

/// 제목과 메뉴. `sure`는 새로 시작을 한 번 눌렀는지다.
pub fn draw(ui: &mut Ui, menu: &Menu, settings: &Settings, saved: bool, sure: bool, time: f32) {
    let k = fit(ui.size);
    let middle = if beside(ui.size) { COLUMN / 2.0 * k + 22.0 * k } else { ui.size.x / 2.0 };
    // 글자가 달과 구름에 묻히지 않게 메뉴 쪽을 어둡게 가라앉힌다.
    if beside(ui.size) {
        for i in 0..12 {
            ui.rect(Vec2::ZERO, Vec2::new((COLUMN + 130.0 - i as f32 * 22.0) * k, ui.size.y), rgba(0x000000, 0.045), 0.0);
        }
    }
    let size = 94.0 * k;
    let at = Vec2::new(middle, 22.0 * k);
    let ember = 0.5 + 0.5 * (time * 1.3).sin();
    ui.text(TITLE, at + Vec2::splat(8.0 * k), size, rgba(0x000000, 0.6), Align::Center);
    ui.text(TITLE, at + Vec2::Y * 3.0 * k, size * 1.0, rgba(0xc2401a, 0.5 + 0.4 * ember), Align::Center);
    outlined(ui, TITLE, at, size, rgba(0xe8c79a, 1.0), Align::Center);
    let head = match menu.page {
        Page::Main => "네 원소와 구름 위의 공주",
        Page::Common => "설정",
        Page::Graphics => "그래픽",
    };
    title(ui, head, Vec2::new(middle, 140.0 * k), 20.0 * k, 340.0 * k, k);

    let rows = menu.rows(saved);
    let step = 42.0;
    let size = Vec2::new(392.0, rows.len() as f32 * step + 66.0) * k;
    let top = if beside(ui.size) { 224.0 * k } else { ui.size.y - size.y - 40.0 * k };
    let at = Vec2::new(middle - size.x / 2.0, top);
    ui.frame(Skin::Scroll, at, size, 2.0 * k, Vec4::ONE);
    for (n, &row) in rows.iter().enumerate() {
        let at = at + Vec2::new(18.0, 16.0 + n as f32 * step) * k;
        let (icon, name, value, text) = about(row, settings, saved, sure);
        let chosen = n == menu.row;
        let ink = rgba(if chosen { INK } else { CREAM }, 1.0);
        if chosen {
            ui.frame(Skin::Chosen, at, Vec2::new(356.0, step - 3.0) * k, 2.0 * k, Vec4::ONE);
            let color = if row == Row::Over && sure { RED } else { GOLD };
            ui.text(text, at.with_y(top + size.y - 42.0 * k) + Vec2::X * 178.0 * k, 16.0 * k, rgba(color, 1.0), Align::Center);
        }
        ui.icon(icon, at + Vec2::new(12.0, 4.0) * k, dots(16.0, 2.0 * k), Vec4::ONE);
        ui.text(name, at + Vec2::new(54.0, 7.0) * k, 20.0 * k, ink, Align::Left);
        let shown = if chosen && !value.is_empty() { format!("< {value} >") } else { value };
        ui.text(&shown, at + Vec2::new(340.0, 7.0) * k, 20.0 * k, ink, Align::Right);
    }
    let help = "Space, Enter, 패드 A: 누르기    Esc, 패드 B: 뒤로";
    outlined(ui, help, Vec2::new(middle, ui.size.y - 32.0 * k), 15.0 * k, rgba(CREAM, 0.9), Align::Center);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 어느 쪽에서나 모든 줄에 닿고, 뒤로 가면 들어왔던 줄에 선다.
    #[test]
    fn menu_reaches_every_row_and_comes_back() {
        for saved in [false, true] {
            let mut menu = Menu::new(Page::Main);
            assert_eq!(menu.press(Key::Yes, saved), Some(Wish::Start));
            assert_eq!(menu.press(Key::Right, saved), None);
            for page in [Page::Common, Page::Graphics] {
                while menu.rows(saved)[menu.row] != Row::Open(page) {
                    menu.press(Key::Down, saved);
                }
                menu.press(Key::Yes, saved);
                assert_eq!(menu.page, page);
                // 줄마다 값을 바꾸고, 맨 끝의 뒤로에 이른다.
                while menu.rows(saved)[menu.row] != Row::Back {
                    assert!(matches!(menu.press(Key::Left, saved), Some(Wish::Set(_, -1) | Wish::Turn(_, -1))));
                    menu.press(Key::Down, saved);
                }
                menu.press(Key::Yes, saved);
                assert_eq!((menu.page, menu.rows(saved)[menu.row]), (Page::Main, Row::Open(page)));
            }
            menu.press(Key::Down, saved);
            assert_eq!(menu.press(Key::Yes, saved), Some(Wish::Quit));
            menu.press(Key::Down, saved);
            assert_eq!(menu.press(Key::Yes, saved), Some(Wish::Start));
            menu.press(Key::Down, saved);
            assert_eq!(menu.press(Key::Yes, saved), saved.then_some(Wish::Over));
        }
    }

    /// 긴 설명도 양피지 안에 들어간다.
    #[test]
    fn words_fit_the_parchment() {
        let ui = Ui::new(Vec2::new(1280.0, 720.0));
        let settings = Settings::default();
        for page in [Page::Main, Page::Common, Page::Graphics] {
            for row in Menu::new(page).rows(true) {
                for sure in [false, true] {
                    let (_, name, value, text) = about(row, &settings, true, sure);
                    assert!(ui.width(text, 16.0) < 376.0, "{text}");
                    assert!(ui.width(name, 20.0) + ui.width(&format!("< {value} >"), 20.0) < 280.0, "{name}");
                }
            }
        }
    }
}
