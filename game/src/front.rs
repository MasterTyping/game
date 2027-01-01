//! 시작 화면의 메뉴. 시작하기 전에 소리와 그래픽을 바꾼다.

use glam::{Vec2, Vec4};
use sim::Choice;

use crate::hud::{ASH, BONE, INK, QUILL, RUST, SUBTITLE, TITLE, gilded, prompts, rgba, setting, within};
use crate::lang::{LANGS, fill, tr};
use crate::settings::{DETAILS, Knob, Settings};
use crate::title::{COLUMN, beside, fit};
use crate::ui::{Align, Style, Ui};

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
    /// 조작 화면을 연다.
    Pads,
    Lang,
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
    Lang(i32),
    Pads,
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
            Page::Main => [Row::Start, Row::Over, Row::Open(Page::Common), Row::Open(Page::Graphics), Row::Pads, Row::Lang, Row::Quit].into_iter().filter(|r| saved || *r != Row::Over).collect(),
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
            Row::Lang => return Some(Wish::Lang(step)),
            _ if key != Key::Yes => {}
            Row::Start => return Some(Wish::Start),
            Row::Over => return Some(Wish::Over),
            Row::Pads => return Some(Wish::Pads),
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

/// 이름, 지금 값, 골랐을 때 보이는 설명.
fn about(row: Row, settings: &Settings, saved: bool, sure: bool) -> (&'static str, String, &'static str) {
    let none = String::new;
    let on = |on: bool| if on { "켬" } else { "끔" }.to_owned();
    let g = &settings.graphics;
    match row {
        Row::Start => (if saved { "이어하기" } else { "시작" }, none(), "혼자서도 되고, 언제든 둘이 할 수 있다"),
        Row::Over => ("새로 시작", none(), if sure { "한 번 더 누르면 지금까지의 기록을 치운다" } else { "처음부터 다시 한다" }),
        Row::Open(Page::Graphics) => ("그래픽", none(), "화면의 품질과 빠르기를 고른다"),
        Row::Open(_) => ("설정", none(), "소리 크기와 화면의 흔들림을 고른다"),
        Row::Pads => ("조작", none(), "키와 버튼을 보고, 컨트롤러의 버튼을 바꾼다"),
        // 지금 언어를 못 읽어도 찾을 수 있게 영어를 함께 적는다.
        Row::Lang => ("언어 / Language", LANGS[settings.lang].name.to_owned(), "화면에 나오는 글의 언어를 바꾼다"),
        Row::Quit => ("끝내기", none(), "게임을 닫는다"),
        Row::Back => ("뒤로", none(), "바꾼 것은 바로 저장된다"),
        Row::Set(choice) => {
            let (_, name, value) = setting(settings, choice);
            let text = match choice {
                Choice::Screen => "창과 전체 화면을 바꾼다",
                Choice::Calm => "시점을 바꾸지 않고 되도록 뒤에서 따라간다",
                _ => "왼쪽과 오른쪽으로 조절한다",
            };
            (name, value, text)
        }
        Row::Turn(Knob::Detail) => ("3D 해상도", format!("{}%", DETAILS[g.detail as usize]), "낮추면 가장 크게 빨라진다"),
        Row::Turn(Knob::Shadow) => ("그림자", ["끔", "낮음", "보통", "높음"][g.shadow as usize].to_owned(), "높일수록 그림자의 가장자리가 또렷하다"),
        Row::Turn(Knob::Smooth) => ("계단 현상 줄이기", on(g.smooth), "물체의 가장자리를 매끄럽게 한다"),
        Row::Turn(Knob::Glow) => ("빛 번짐", on(g.glow), "밝은 빛이 둘레로 번진다"),
        Row::Turn(Knob::Shade) => ("구석 그늘", on(g.shade), "틈과 물체의 발치를 어둡게 한다"),
        Row::Turn(Knob::Sync) => ("수직 동기화", on(g.sync), "끄면 빨라지지만 화면이 찢어져 보일 수 있다"),
    }
}

/// 어둠에서 떠오른 글자.
pub(crate) fn heading(ui: &mut Ui, text: &str, middle: Vec2, size: f32, shown: f32) {
    for (far, alpha) in [(0.13, 0.12), (0.09, 0.25), (0.05, 0.6)] {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, 1.8)] {
            ui.titled(|ui| ui.text(text, middle + Vec2::new(x, y) * size * far, size, rgba(INK, alpha * shown), Align::Center));
        }
    }
    gilded(ui, text, middle, size, shown, Align::Center);
}

/// 제목과 메뉴. `sure`는 새로 시작을 한 번 눌렀는지이고, `aside`는 이번에 치워 둔 옛 기록의 이름이다.
pub fn draw(ui: &mut Ui, menu: &Menu, settings: &Settings, saved: bool, sure: bool, aside: Option<&str>, time: f32) {
    let k = fit(ui.size);
    let wide = beside(ui.size);
    let middle = if wide { COLUMN / 2.0 * k + 22.0 * k } else { ui.size.x / 2.0 };
    let size = (72.0 * k).min(400.0 * k / ui.titled(|ui| ui.width(TITLE, 1.0)));
    heading(ui, TITLE, Vec2::new(middle, 110.0 * k - size), size, 1.0);
    let head = match menu.page {
        Page::Main => SUBTITLE,
        Page::Common => "설정",
        Page::Graphics => "그래픽",
    };
    // 영어로 보면 이름과 영어 이름이 같다.
    if head != tr(TITLE) {
        heading(ui, head, Vec2::new(middle, 158.0 * k), 25.0 * k, 1.0);
    }
    ui.frame(Style::Rule, Vec2::new(middle - 190.0 * k, 136.0 * k), Vec2::new(380.0, 12.0) * k, k, Vec4::ONE);

    let rows = menu.rows(saved);
    let step = 44.0;
    let size = Vec2::new(384.0, rows.len() as f32 * step + 74.0) * k;
    let top = if wide { ui.size.y - size.y - 74.0 * k } else { ui.size.y - size.y - 44.0 * k };
    let at = Vec2::new(middle - size.x / 2.0, top);
    ui.frame(Style::Slab, at, size, 1.2 * k, Vec4::ONE);
    for (n, &row) in rows.iter().enumerate() {
        let at = at + Vec2::new(16.0, 20.0 + n as f32 * step) * k;
        let (name, value, text) = about(row, settings, saved, sure);
        let chosen = n == menu.row;
        let ink = rgba(if chosen { BONE } else { QUILL }, 1.0);
        if chosen {
            let light = 1.05 + 0.13 * (time * 3.0).sin();
            ui.frame(Style::Chosen, at, Vec2::new(352.0, step - 4.0) * k, k, Vec4::new(light, light, light, 1.0));
            // 옛 기록이 사라진 줄 알지 않게, 시작하려는 사람에게 먼저 알린다.
            let text = aside.filter(|_| row == Row::Start).map_or(text.to_owned(), |name| fill("옛 게임의 기록은 {0}에 남겨 두었다", &[&name]));
            ui.text(&text, Vec2::new(middle, top + size.y - 45.0 * k), within(ui, &text, 16.0 * k, 330.0 * k), rgba(RUST, 1.0), Align::Center);
        }
        ui.text(name, at + Vec2::new(20.0, 6.0) * k, 22.0 * k, ink, Align::Left);
        let shown = if chosen && !value.is_empty() { format!("< {} >", tr(&value)) } else { value };
        ui.text(&shown, at + Vec2::new(332.0, 7.0) * k, 20.0 * k, ink, Align::Right);
    }
    let help = [("Space", ""), ("Enter", ""), ("패드 A", "누르기"), ("Esc", ""), ("패드 B", "뒤로")];
    prompts(ui, &help, Vec2::new(middle, ui.size.y - 33.0 * k), 15.0 * k, 400.0 * k, rgba(ASH, 1.0), Align::Center);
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
            assert_eq!(menu.press(Key::Yes, saved), Some(Wish::Pads));
            menu.press(Key::Down, saved);
            assert_eq!(menu.press(Key::Left, saved), Some(Wish::Lang(-1)));
            menu.press(Key::Down, saved);
            assert_eq!(menu.press(Key::Yes, saved), Some(Wish::Quit));
            menu.press(Key::Down, saved);
            assert_eq!(menu.press(Key::Yes, saved), Some(Wish::Start));
            menu.press(Key::Down, saved);
            assert_eq!(menu.press(Key::Yes, saved), saved.then_some(Wish::Over));
        }
    }

    /// 어느 언어에서나 긴 설명도 판 안에 들어간다.
    #[test]
    fn words_fit_the_slab() {
        let ui = Ui::new(Vec2::new(1280.0, 720.0));
        for lang in 0..LANGS.len() {
            crate::lang::set(lang);
            let settings = Settings { lang, ..Settings::default() };
            for page in [Page::Main, Page::Common, Page::Graphics] {
                for row in Menu::new(page).rows(true) {
                    for sure in [false, true] {
                        let (name, value, text) = about(row, &settings, true, sure);
                        assert!(ui.width(text, 16.0) < 376.0, "{}", tr(text));
                        assert!(ui.width(name, 22.0) + ui.width(&format!("< {} >", tr(&value)), 20.0) < 308.0, "{}", tr(name));
                    }
                }
            }
        }
    }
}
