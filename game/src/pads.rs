//! 조작 화면. 두 키보드 자리와 컨트롤러의 버튼을 한 표로 보여 주고, 컨트롤러의 버튼이 하는 일을 바꾼다.

use gilrs::ev::Code;
use gilrs::{Axis, Button, Gamepad, MappingSource, PowerInfo};
use glam::{Vec2, Vec4};
use serde_json::Value;
use sim::rpg::{ELEMENTS, Element};

use crate::front::Key;
use crate::lang::{fill, tr};
use crate::hud::{BONE, Buttons, DYES, FADED, GOLD, GREEN, QUILL, RUST, buttons, prompts, rgba, scale, title};
use crate::ui::{Align, Style, Ui};
use crate::Device;

/// 버튼이 하는 일. `Binds`의 순서이고 저장 파일의 순서이기도 하다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Deed {
    Jump,
    Attack,
    Special,
    Dash,
    Roll,
    Swap,
    Menu,
    Spell,
    Next,
    Other,
}

const DEEDS: [(Deed, &str); 10] = [
    (Deed::Jump, "점프"),
    (Deed::Attack, "공격"),
    (Deed::Special, "특수 동작"),
    (Deed::Dash, "대시"),
    (Deed::Roll, "구르기"),
    (Deed::Swap, "무기 바꾸기"),
    (Deed::Menu, "메뉴"),
    (Deed::Spell, "원소 스킬"),
    (Deed::Next, "다음 원소"),
    (Deed::Other, "짝의 스킬 (혼자일 때)"),
];

/// 저장할 때의 이름과 화면에 보이는 이름. 능력치 창과 나가기에 쓰는 Select와 운영체제가 쓰는 가운데 버튼은 고를 수 없다.
const NAMES: [(Button, &str, &str); 17] = [
    (Button::South, "South", "A"),
    (Button::East, "East", "B"),
    (Button::West, "West", "X"),
    (Button::North, "North", "Y"),
    (Button::C, "C", "C"),
    (Button::Z, "Z", "Z"),
    (Button::LeftTrigger, "LeftTrigger", "LB"),
    (Button::LeftTrigger2, "LeftTrigger2", "LT"),
    (Button::RightTrigger, "RightTrigger", "RB"),
    (Button::RightTrigger2, "RightTrigger2", "RT"),
    (Button::Start, "Start", "Start"),
    (Button::LeftThumb, "LeftThumb", "L3"),
    (Button::RightThumb, "RightThumb", "R3"),
    (Button::DPadUp, "DPadUp", "십자 위"),
    (Button::DPadDown, "DPadDown", "십자 아래"),
    (Button::DPadLeft, "DPadLeft", "십자 왼쪽"),
    (Button::DPadRight, "DPadRight", "십자 오른쪽"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bind {
    Known(Button),
    /// 라이브러리가 모르는 컨트롤러의 버튼. 운영체제가 준 번호다.
    Raw(u32),
}

impl Bind {
    /// 고를 수 없는 버튼이면 `None`.
    pub fn of(button: Button, code: Code) -> Option<Self> {
        match button {
            Button::Unknown => Some(Self::Raw(code.into_u32())),
            _ => NAMES.iter().any(|n| n.0 == button).then_some(Self::Known(button)),
        }
    }

    /// PlayStation의 L2처럼 이름을 아는 컨트롤러가 이름 없는 신호를 함께 보내면 한 버튼이 둘로 보이므로 버린다.
    pub fn echo(button: Button, pad: &Gamepad) -> bool {
        button == Button::Unknown && pad.mapping_source() == MappingSource::SdlMappings
    }

    fn down(self, pad: &Gamepad) -> bool {
        match self {
            Self::Known(button) => pad.is_pressed(button),
            Self::Raw(raw) => pad.state().buttons().any(|(code, data)| code.into_u32() == raw && data.is_pressed()),
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Known(button) => NAMES.iter().find(|n| n.0 == button).map_or("?", |n| n.2).to_owned(),
            // 리눅스의 번호는 위쪽 자리에 종류가 들어 있다.
            Self::Raw(raw) => fill("버튼 {0}", &[&(raw & 0xffff)]),
        }
    }

    fn save(self) -> Value {
        match self {
            Self::Known(button) => NAMES.iter().find(|n| n.0 == button).map(|n| n.1).into(),
            Self::Raw(raw) => raw.into(),
        }
    }

    fn load(value: &Value) -> Option<Self> {
        match value {
            Value::String(name) => NAMES.iter().find(|n| n.1 == name).map(|n| Self::Known(n.0)),
            _ => value.as_u64().and_then(|raw| raw.try_into().ok()).map(Self::Raw),
        }
    }
}

/// 동작마다 버튼 하나. 두 동작이 같은 버튼을 쓰지 않는다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Binds([Bind; DEEDS.len()]);

impl Default for Binds {
    fn default() -> Self {
        Self([Button::South, Button::West, Button::East, Button::RightTrigger, Button::RightTrigger2, Button::North, Button::Start, Button::LeftTrigger, Button::LeftTrigger2, Button::LeftThumb].map(Bind::Known))
    }
}

impl Binds {
    pub fn get(&self, deed: Deed) -> Bind {
        self.0[deed as usize]
    }

    /// 아무 동작에도 쓰지 않는 버튼인지.
    pub fn free(&self, button: Button) -> bool {
        !self.0.contains(&Bind::Known(button))
    }

    pub fn label(&self, deed: Deed) -> String {
        self.get(deed).label()
    }

    pub fn down(&self, deed: Deed, pad: &Gamepad) -> bool {
        self.get(deed).down(pad)
    }

    fn deed(&self, bind: Bind) -> Option<usize> {
        self.0.iter().position(|b| *b == bind)
    }

    /// 다른 동작이 쓰던 버튼이면 서로 맞바꾸고 그 동작을 돌려준다.
    fn set(&mut self, deed: usize, bind: Bind) -> Option<usize> {
        let other = self.deed(bind).filter(|o| *o != deed);
        if let Some(other) = other {
            self.0[other] = self.0[deed];
        }
        self.0[deed] = bind;
        other
    }

    pub fn save(&self) -> Value {
        self.0.map(Bind::save).to_vec().into()
    }

    /// 하나라도 이상하면 누를 수 없는 동작이 생기므로 모두 처음 값으로 둔다. 원소 스킬이 생기기 전에 저장한 것은 모자란 동작만 채운다.
    pub fn load(value: &Value) -> Self {
        let read = || {
            let mut binds: Vec<Bind> = value.as_array()?.iter().map(Bind::load).collect::<Option<_>>()?;
            while binds.len() < DEEDS.len() {
                let usual = Self::default().0[binds.len()];
                let left = NAMES.iter().map(|n| Bind::Known(n.0)).filter(|b| !matches!(b, Bind::Known(Button::C | Button::Z)));
                binds.push([usual].into_iter().chain(left).find(|b| !binds.contains(b))?);
            }
            let twice = binds.iter().enumerate().any(|(n, b)| binds[..n].contains(b));
            binds.try_into().ok().filter(|_| !twice).map(Self)
        };
        read().unwrap_or_default()
    }
}

/// 다음 원소 버튼을 누른 채 누르면 원소를 바로 고르는 버튼. `ELEMENTS`의 차례다.
const FACES: [Button; 4] = [Button::North, Button::West, Button::South, Button::East];
const CROSS: [Button; 4] = [Button::DPadUp, Button::DPadLeft, Button::DPadDown, Button::DPadRight];

/// 원소를 고르는 손놀림. 짧게 누르면 다음 원소, 누른 채 다른 버튼을 누르면 그 원소다.
#[derive(Default)]
pub struct Quick {
    held: bool,
    /// 누른 채 골랐으므로 놓을 때 다음 원소로 넘기지 않는다.
    used: bool,
    old: [bool; 4],
    /// 고르느라 누른 버튼. 손을 뗄 때까지 제 일을 하지 않는다.
    taken: [bool; 4],
    pub next: bool,
    pub pick: Option<Element>,
}

impl Quick {
    pub fn read(&mut self, pad: Option<&Gamepad>, binds: &Binds) {
        let Some(pad) = pad else { return *self = Self::default() };
        let faces = FACES.map(|b| pad.is_pressed(b) && binds.get(Deed::Next) != Bind::Known(b));
        let cross = CROSS.map(|b| pad.is_pressed(b) && binds.free(b));
        self.step(binds.down(Deed::Next, pad), faces, cross);
    }

    fn step(&mut self, held: bool, faces: [bool; 4], cross: [bool; 4]) {
        self.taken = std::array::from_fn(|n| faces[n] && (self.taken[n] || held && !self.old[n]));
        self.old = faces;
        let chosen = |all: [bool; 4]| all.iter().position(|&b| b).map(|n| ELEMENTS[n]);
        self.pick = chosen(self.taken).or(chosen(cross));
        self.used = (self.used || self.taken.contains(&true) || held && cross.contains(&true)) && (held || self.held);
        self.next = self.held && !held && !self.used;
        self.held = held;
    }

    pub fn takes(&self, bind: Bind) -> bool {
        FACES.iter().zip(self.taken).any(|(&b, taken)| taken && bind == Bind::Known(b))
    }
}

/// 조이스틱이라고 알리는 키보드가 있어, 막대도 A도 없으면 컨트롤러로 보지 않는다.
pub fn real(pad: &Gamepad) -> bool {
    pad.axis_code(Axis::LeftStickX).is_some() || pad.button_code(Button::South).is_some()
}

/// 연결된 컨트롤러 하나의 지금 모습.
pub struct Pad {
    pub name: String,
    /// 이 컨트롤러를 쥔 사람.
    pub seat: Option<usize>,
    pub power: PowerInfo,
    pub stick: Vec2,
    /// 눌려 있는 동작.
    pub down: [bool; DEEDS.len()],
}

impl Pad {
    pub fn of(pad: &Gamepad, seat: Option<usize>, binds: &Binds) -> Self {
        Self {
            name: pad.name().to_owned(),
            seat,
            power: pad.power_info(),
            stick: Vec2::new(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY)),
            down: binds.0.map(|b| b.down(pad)),
        }
    }
}

/// 맨 위는 아무것도 바꾸지 않고 모든 버튼을 눌러 보는 줄이다. 동작은 그 아래로 차례대로다.
const TEST: usize = 0;
const FIRST: usize = TEST + 1;
const RESET: usize = FIRST + DEEDS.len();
const CLOSE: usize = RESET + 1;

#[derive(Default)]
pub struct Console {
    row: usize,
    /// 고른 동작에 쓸 버튼을 누르기를 기다린다.
    waiting: bool,
    /// 방금 일어난 일.
    note: String,
}

impl Console {
    pub fn waiting(&self) -> bool {
        self.waiting
    }

    /// A와 B도 눌러 보기만 하는 줄에 있다.
    pub fn testing(&self) -> bool {
        self.row == TEST
    }

    /// 줄을 옮기거나 고른다. 화면을 닫아야 하면 `false`.
    pub fn press(&mut self, key: Key, binds: &mut Binds, connected: bool) -> bool {
        if self.waiting {
            // 바꾸는 중에 키보드로는 그만두기만 한다.
            if key == Key::Back {
                self.cancel();
            }
            return true;
        }
        match key {
            Key::Up => self.row = (self.row + CLOSE) % (CLOSE + 1),
            Key::Down => self.row = (self.row + 1) % (CLOSE + 1),
            Key::Back => return false,
            Key::Yes if self.row == CLOSE => return false,
            Key::Yes if self.row == RESET => {
                *binds = Binds::default();
                self.note = "모든 버튼을 처음 값으로 돌렸다".into();
            }
            Key::Yes if self.row == TEST => {}
            Key::Yes if connected => {
                self.waiting = true;
                self.note.clear();
            }
            Key::Yes => self.note = "컨트롤러를 연결해야 버튼을 바꿀 수 있다".into(),
            Key::Left | Key::Right => {}
        }
        true
    }

    fn cancel(&mut self) {
        self.waiting = false;
        self.note = "바꾸지 않았다".into();
    }

    /// 컨트롤러의 버튼이 눌렸다. 바꾸는 중이면 그 버튼을 쓰고, 아니면 무슨 버튼인지 알려 준다.
    pub fn take(&mut self, bind: Option<Bind>, binds: &mut Binds) {
        let Some(bind) = bind else {
            if self.waiting {
                self.cancel();
            } else {
                self.note = "이 버튼에는 동작을 넣을 수 없다".into();
            }
            return;
        };
        let label = bind.label();
        if !std::mem::take(&mut self.waiting) {
            self.note = fill("누른 버튼: {0}   동작: {1}", &[&label, &binds.deed(bind).map_or("없음", |d| DEEDS[d].1)]);
            return;
        }
        let deed = self.row - FIRST;
        let name = DEEDS[deed].1;
        self.note = match binds.set(deed, bind) {
            Some(other) => fill(TRADED, &[&name, &label, &DEEDS[other].1, &binds.0[other].label()]),
            None => fill("{0}: {1}", &[&name, &label]),
        };
    }
}

const TRADED: &str = "{0}: {1}   {2}: {3}   (서로 맞바꿨다)";

fn power(power: PowerInfo) -> String {
    match power {
        // 배터리를 알려 주지 않는 블루투스 컨트롤러도 `Wired`로 온다.
        PowerInfo::Unknown | PowerInfo::Wired => String::new(),
        PowerInfo::Discharging(left) => fill("배터리 {0}%", &[&left]),
        PowerInfo::Charging(left) => fill("충전 중 {0}%", &[&left]),
        PowerInfo::Charged => "충전 끝".into(),
    }
}

/// 넘치는 이름은 끝을 줄인다.
fn short(ui: &Ui, text: &str, size: f32, wide: f32) -> String {
    if ui.width(text, size) <= wide {
        return text.to_owned();
    }
    let mut kept = tr(text).to_owned();
    while !kept.is_empty() && ui.width(&kept, size) + ui.width("...", size) > wide {
        kept.pop();
    }
    kept + "..."
}

/// 한 번에 보이는 컨트롤러의 수. 자리는 둘뿐이다.
const SEEN: usize = 3;

/// 종이에 쓰는 풀색.
const MOSS: u32 = 0x47571a;

/// 표의 칸마다 글자가 끝나는 자리와 그 머리글.
const COLUMNS: [f32; 4] = [325.0, 450.0, 540.0, 713.0];
const HEADS: [(&str, u32); 4] = [("키보드 1P", DYES[0]), ("키보드 2P", DYES[1]), ("2P 키패드", DYES[1]), ("컨트롤러", MOSS)];
/// 2P가 대신 쓸 수 있는 숫자 키패드. `DEEDS`의 차례다.
const NUMPAD: [&str; DEEDS.len()] = ["0", "1", "2", "3", "+", "7", "-", "9", "*", "/"];

/// 바꿀 수 없는 것이 하는 일.
fn fixed(binds: &Binds) -> [(&'static str, [String; 4]); 5] {
    let center = if binds.free(Button::RightThumb) { "R3" } else { "" };
    [
        ("움직이기", ["W A S D", "방향키", "8 4 5 6", "왼쪽 막대"].map(str::to_owned)),
        ("둘러보기", ["마우스", "", "", "오른쪽 막대"].map(str::to_owned)),
        ("시점 되돌리기", ["C, 마우스 가운데", "", "", center].map(str::to_owned)),
        ("능력치와 가방", ["I", "=", ".", "Select"].map(str::to_owned)),
        // `FACES`의 차례다.
        ("바람, 물, 흙, 불 고르기", ["1 2 3 4".to_owned(), "7 8 9 0".to_owned(), String::new(), format!("{} + Y X A B", binds.label(Deed::Next))]),
    ]
}

/// 그 키보드 자리의 키를 `DEEDS`의 차례로 늘어놓는다. 1P는 마우스로도 공격한다.
fn keyboard(set: usize) -> [String; DEEDS.len()] {
    let Buttons { jump, mut attack, mut special, dash, roll, swap, menu, spell, next, other, .. } = buttons(Some(Device::Keyboard(set)), &Binds::default());
    if set == 0 {
        attack = fill("{0}, 마우스 왼쪽", &[&attack]);
        special = fill("{0}, 마우스 오른쪽", &[&special]);
    }
    [jump, attack, special, dash, roll, swap, menu, spell, next, other]
}

/// `playing`이면 놀이를 멈추고 연 것이다.
pub fn draw(ui: &mut Ui, console: &Console, binds: &Binds, pads: &[Pad], playing: bool, time: f32) {
    let k = scale(ui);
    ui.frame(Style::Gloom, Vec2::ZERO, ui.size, k, Vec4::ONE.with_w(0.88));
    let size = Vec2::new(800.0, 684.0) * k;
    let at = (ui.size - size) / 2.0;
    ui.frame(Style::Slab, at, size, 1.2 * k, Vec4::ONE);
    title(ui, "조작", at + Vec2::new(400.0, 22.0) * k, 26.0 * k, 420.0 * k, k);

    let line = |n: f32| at + Vec2::new(40.0, 64.0 + n * 38.0) * k;
    if pads.is_empty() {
        ui.text("연결된 컨트롤러가 없다", at + Vec2::new(400.0, 84.0) * k, 24.0 * k, rgba(RUST, 1.0), Align::Center);
        ui.text("USB나 블루투스로 이 컴퓨터에 연결하면 여기에 바로 나타난다", at + Vec2::new(400.0, 124.0) * k, 18.0 * k, rgba(QUILL, 1.0), Align::Center);
    }
    for (n, pad) in pads.iter().take(SEEN).enumerate() {
        let at = line(n as f32);
        ui.frame(Style::Row, at, Vec2::new(720.0, 36.0) * k, k, Vec4::ONE);
        let (seat, color) = match pad.seat {
            Some(0) => ("1P", MOSS),
            Some(_) => ("2P", MOSS),
            None => ("대기", RUST),
        };
        ui.text(seat, at + Vec2::new(16.0, 8.0) * k, 19.0 * k, rgba(color, 1.0), Align::Left);
        let name = short(ui, &pad.name, 19.0 * k, 450.0 * k);
        ui.text(&name, at + Vec2::new(70.0, 8.0) * k, 19.0 * k, rgba(QUILL, 1.0), Align::Left);
        ui.text(&power(pad.power), at + Vec2::new(664.0, 9.0) * k, 17.0 * k, rgba(QUILL, 1.0), Align::Right);
        // 왼쪽 막대가 기운 쪽
        let middle = at + Vec2::new(692.0, 18.0) * k;
        ui.rect(middle - 13.0 * k, Vec2::splat(26.0 * k), rgba(QUILL, 0.25), 13.0 * k);
        let lean = pad.stick.clamp_length_max(1.0) * Vec2::new(1.0, -1.0) * 8.0 * k;
        ui.rect(middle + lean - 5.0 * k, Vec2::splat(10.0 * k), rgba(RUST, 1.0), 5.0 * k);
    }

    let cell = |ui: &mut Ui, at: Vec2, column: usize, text: &str, ink: Vec4| {
        ui.text(text, at + Vec2::new(COLUMNS[column], 2.0) * k, 17.0 * k, ink, Align::Right);
    };
    let place = |n: usize| at + Vec2::new(40.0, 176.0 + n as f32 * 22.8) * k;
    // 고를 수 있는 줄은 눌러 보는 줄, 표의 머리, 늘 같은 것, 바꿀 수 있는 것의 차례로 놓인다.
    HEADS.into_iter().enumerate().for_each(|(column, (text, color))| cell(ui, place(FIRST), column, text, rgba(color, 1.0)));
    let fixed = fixed(binds);
    for (n, (name, cells)) in fixed.iter().enumerate() {
        let at = place(FIRST + 1 + n);
        ui.frame(Style::Row, at, Vec2::new(720.0, 21.0) * k, k, Vec4::ONE);
        ui.text(name, at + Vec2::new(20.0, 2.0) * k, 17.0 * k, rgba(QUILL, 1.0), Align::Left);
        cells.iter().enumerate().for_each(|(column, text)| cell(ui, at, column, text, rgba(QUILL, 1.0)));
    }
    let boards = [keyboard(0), keyboard(1), NUMPAD.map(str::to_owned)];
    let rows = ["버튼 눌러 보기"].into_iter().chain(DEEDS.iter().map(|d| d.1)).chain(["처음 값으로 되돌리기", "닫기"]);
    for (n, name) in rows.enumerate() {
        // 바꿀 수 없는 줄은 고르지 않고 지나간다.
        let at = place(if n < FIRST { n } else { n + 1 + fixed.len() });
        let chosen = console.row == n;
        ui.frame(if chosen { Style::Chosen } else { Style::Row }, at, Vec2::new(720.0, 21.0) * k, k, Vec4::ONE);
        let deed = (FIRST..RESET).contains(&n).then(|| n - FIRST);
        let down = deed.is_some_and(|d| pads.iter().any(|p| p.down[d]));
        if down {
            ui.rect(at + Vec2::new(6.0, 3.0) * k, Vec2::new(708.0, 16.0) * k, rgba(GREEN, 0.9), 2.0 * k);
        }
        let ink = rgba(if chosen && !down { BONE } else { QUILL }, 1.0);
        ui.text(name, at + Vec2::new(20.0, 2.0) * k, 17.0 * k, ink, Align::Left);
        if let Some(deed) = deed {
            boards.iter().enumerate().for_each(|(column, keys)| cell(ui, at, column, &keys[deed], ink));
        }
        let value = match deed {
            _ if chosen && console.waiting => "새 버튼을 누르세요".to_owned(),
            Some(deed) => binds.0[deed].label(),
            None => String::new(),
        };
        let ink = if chosen && console.waiting { rgba(GOLD, 0.75 + 0.25 * (time * 5.0).sin()) } else { ink };
        cell(ui, at, 3, &value, ink);
    }

    let note = match () {
        _ if !console.note.is_empty() => console.note.as_str(),
        _ if console.waiting => "이미 쓰는 버튼을 누르면 두 동작을 맞바꾼다",
        _ if pads.len() > SEEN => "먼저 연결된 셋만 보인다",
        _ if playing && pads.iter().any(|p| p.seat.is_none()) => "대기 중인 컨트롤러는 놀이로 돌아가 A를 누르면 들어온다",
        _ if console.testing() => "아무 버튼이나 누르면 그 버튼이 하는 일이 켜진다",
        _ => "바꿀 동작을 고르고 누른 뒤 새 버튼을 누른다",
    };
    ui.text(note, at + Vec2::new(400.0, 610.0) * k, 18.0 * k, rgba(RUST, 1.0), Align::Center);
    let help: &[(&str, &str)] = match () {
        _ if console.waiting => &[("Esc", ""), ("패드 Select", "그만두기")],
        _ if console.testing() => &[("위아래", "바꿀 동작 고르기"), ("Esc", "닫기")],
        _ => &[("위아래", "고르기"), ("Space", ""), ("Enter", ""), ("패드 A", "누르기"), ("Esc", ""), ("패드 B", "닫기")],
    };
    prompts(ui, help, at + Vec2::new(400.0, 640.0) * k, 15.0 * k, 720.0 * k, rgba(FADED, 1.0), Align::Center);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::LANGS;

    const LB: Bind = Bind::Known(Button::LeftTrigger);
    const B: Bind = Bind::Known(Button::East);

    fn distinct(binds: &Binds) -> bool {
        (0..DEEDS.len()).all(|n| binds.deed(binds.0[n]) == Some(n))
    }

    #[test]
    fn a_used_button_trades_places() {
        for (n, (deed, _)) in DEEDS.iter().enumerate() {
            assert_eq!(*deed as usize, n);
        }
        let (mut console, mut binds) = (Console::default(), Binds::default());
        // 맨 윗줄에서는 무엇을 눌러도 바뀌지 않는다.
        assert!(console.press(Key::Yes, &mut binds, true) && console.testing() && !console.waiting());
        console.take(Some(LB), &mut binds);
        assert_eq!(binds, Binds::default());
        console.press(Key::Down, &mut binds, true);
        for (bind, jump, special) in [(LB, LB, B), (B, B, LB), (B, B, LB)] {
            assert!(console.press(Key::Yes, &mut binds, true) && console.waiting());
            console.take(Some(bind), &mut binds);
            assert!(!console.waiting() && distinct(&binds));
            assert_eq!((binds.get(Deed::Jump), binds.get(Deed::Special)), (jump, special));
        }
    }

    #[test]
    fn waiting_can_always_be_given_up() {
        let (mut console, mut binds) = (Console::default(), Binds::default());
        console.press(Key::Down, &mut binds, true);
        assert!(console.press(Key::Yes, &mut binds, false) && !console.waiting());
        console.press(Key::Yes, &mut binds, true);
        assert!(console.press(Key::Back, &mut binds, true) && !console.waiting());
        console.press(Key::Yes, &mut binds, true);
        console.take(None, &mut binds);
        assert!(!console.waiting() && binds == Binds::default());
        assert!(!console.press(Key::Back, &mut binds, true));
        // 맨 위에서 위로 가면 닫기, 그 위는 되돌리기다.
        console.press(Key::Up, &mut binds, true);
        console.press(Key::Up, &mut binds, true);
        assert!(!console.press(Key::Yes, &mut binds, true));
        binds.set(0, LB);
        console.press(Key::Up, &mut binds, true);
        assert!(console.press(Key::Yes, &mut binds, true));
        assert_eq!(binds, Binds::default());
    }

    #[test]
    fn a_short_press_goes_on_and_a_held_one_picks() {
        let mut q = Quick::default();
        let (none, west) = ([false; 4], [false, true, false, false]);
        let mut feel = |held, faces, cross| {
            q.step(held, faces, cross);
            (q.next, q.pick, q.takes(Bind::Known(Button::West)))
        };
        // 짧게 누르면 놓을 때 한 번만 넘어간다.
        assert_eq!([feel(true, none, none), feel(false, none, none), feel(false, none, none)].map(|f| f.0), [false, true, false]);
        // 누른 채 X를 누르면 물이고, 공격은 나가지 않는다. 먼저 손을 떼도 X를 놓기 전에는 그대로다.
        assert_eq!([feel(true, none, none), feel(true, west, none)], [(false, None, false), (false, Some(Element::Water), true)]);
        assert_eq!(feel(false, west, none), (false, Some(Element::Water), true));
        assert_eq!([feel(false, none, none), feel(false, west, none)], [(false, None, false); 2]);
        // 먼저 누르고 있던 버튼은 제 일을 계속한다.
        assert_eq!(feel(true, west, none), (false, None, false));
        assert_eq!([feel(false, none, none).0, feel(false, none, none).0], [true, false]);
        assert_eq!(feel(false, none, [false, false, false, true]).1, Some(Element::Fire));
        // 누른 채 십자로 골라도 놓을 때 넘어가지 않는다.
        assert_eq!([feel(false, none, none).0, feel(true, none, west).0, feel(true, none, none).0, feel(false, none, none).0], [false; 4]);
    }

    /// 스킬이 생기기 전의 설정은 바꿔 둔 버튼을 그대로 두고 모자란 것만 채운다.
    #[test]
    fn older_binds_keep_their_changes() {
        let mut old = Binds::default().save();
        old.as_array_mut().unwrap().truncate(7);
        old[Deed::Jump as usize] = "LeftTrigger".into();
        let binds = Binds::load(&old);
        assert!(distinct(&binds) && binds.get(Deed::Jump) == LB && binds.get(Deed::Dash) == Binds::default().get(Deed::Dash));
        assert_eq!(binds.get(Deed::Next), Binds::default().get(Deed::Next));
    }

    #[test]
    fn binds_survive_saving_and_odd_files() {
        let mut binds = Binds::default();
        binds.set(Deed::Dash as usize, Bind::Raw(65824));
        binds.set(Deed::Menu as usize, B);
        assert_eq!(Binds::load(&binds.save()), binds);
        let good = Binds::default().save();
        let mut twice = good.clone();
        twice[1] = twice[0].clone();
        let mut select = good.clone();
        select[0] = "Select".into();
        let mut few = good.clone();
        few.as_array_mut().unwrap().pop();
        for odd in [Value::Null, twice, select, few, "South".into()] {
            assert_eq!(Binds::load(&odd), Binds::default(), "{odd}");
        }
    }

    /// 가장 긴 말도 판 안에 들고, 긴 이름은 줄인다.
    #[test]
    fn words_fit_the_panel() {
        let ui = Ui::new(Vec2::new(1280.0, 720.0));
        for lang in 0..LANGS.len() {
            crate::lang::set(lang);
            for a in NAMES {
                for b in NAMES {
                    for (n, x) in DEEDS.iter().enumerate() {
                        for y in &DEEDS[n + 1..] {
                            let note = fill(TRADED, &[&x.1, &a.2, &y.1, &b.2]);
                            assert!(ui.width(&note, 18.0) < 660.0, "{note}");
                        }
                    }
                }
            }
            // 이름과 칸의 글이 서로 닿지 않는다.
            let binds = Binds::default();
            let deeds = DEEDS.iter().enumerate().map(|(n, d)| (d.1, [keyboard(0)[n].clone(), keyboard(1)[n].clone(), NUMPAD[n].to_owned(), "새 버튼을 누르세요".to_owned()]));
            let heads = ("", HEADS.map(|h| h.0.to_owned()));
            for (name, cells) in deeds.chain(fixed(&binds)).chain([heads]) {
                let mut end = 20.0 + ui.width(name, 17.0);
                for (cell, column) in cells.iter().zip(COLUMNS).filter(|(cell, _)| !cell.is_empty()) {
                    assert!(end + 8.0 < column - ui.width(cell, 17.0), "{name}: {cell}");
                    end = column;
                }
            }
        }
        let name = short(&ui, &"Wireless ".repeat(20), 19.0, 450.0);
        assert!(name.ends_with("...") && ui.width(&name, 19.0) <= 450.0);
    }
}
