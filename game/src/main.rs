#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod anim;
mod arms;
mod ari;
mod belfry;
mod byeotnwi;
mod glass;
mod keep;
mod clock;
mod critters;
mod credits;
mod crystal;
mod dangmok;
mod devices;
mod door;
mod dressing;
mod forms;
mod front;
mod folk;
mod fx;
mod garden;
mod golem;
mod greng;
mod hall;
mod heart;
mod hub;
mod hud;
mod lang;
mod lantern;
mod links;
mod models;
mod neosae;
mod neosae_moves;
mod outside;
mod pads;
mod jekkak;
mod palang;
mod post;
mod punch;
mod puppet;
mod render;
mod ring;
mod roof;
mod roof_air;
mod rooms;
mod save;
mod settings;
mod shapes;
mod shops;
mod sound;
mod steeple;
mod summit;
mod spells;
mod theatre;
mod thief;
mod throne;
mod title;
mod ui;
mod weather;
mod well;
mod works;
mod worn;

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anim::{Animator, Cast, Skeleton};
use door::Veil;
use critters::Critters;
use forms::Form;
use front::{Key, Menu, Page, Wish};
use pads::{Bind, Console, Deed, Pad, Quick};
use puppet::{Puppet, Stage, Troupe};
use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};
use glam::{Quat, Vec2, Vec3, Vec4};
use lang::{fill, tr};
use render::{Frame, Instance, Renderer, Sky, Split, flatten, view_rects};
use ui::Ui;
use settings::{Graphics, Settings};
use sound::{Effect, Sound, Track};
use sim::ball::BALL_WARNING;
use sim::boss::SLAM;
use sim::camera::{Pose, smooth};
use sim::castle::{PLACES, Place};
use sim::level::Level;
use sim::sign::Prize;
use sim::rpg::{ELEMENTS, Event};
use sim::story::{Mood, Scene, Speaker};
use sim::{Choice, DT, Input, Player, STOMP_HIT, STOMP_TICKS, State, World};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Fullscreen, Icon, Window, WindowId};

/// 앞, 뒤, 왼쪽, 오른쪽, 점프, 구르기, 공격, 특수 동작, 대시, 무기 바꾸기, 메뉴, 원소 스킬, 다음 원소, 짝의 스킬
type Keys = [KeyCode; 14];
const KEYS: [Keys; 2] = [
    [
        KeyCode::KeyW,
        KeyCode::KeyS,
        KeyCode::KeyA,
        KeyCode::KeyD,
        KeyCode::Space,
        KeyCode::ShiftLeft,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyE,
        KeyCode::KeyQ,
        KeyCode::Tab,
        KeyCode::KeyR,
        KeyCode::KeyT,
        KeyCode::KeyV,
    ],
    [
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
        KeyCode::Enter,
        KeyCode::ShiftRight,
        KeyCode::Period,
        KeyCode::Slash,
        KeyCode::Comma,
        KeyCode::Semicolon,
        KeyCode::Backspace,
        KeyCode::Quote,
        KeyCode::BracketLeft,
        KeyCode::Backslash,
    ],
];
/// `ELEMENTS`의 차례로 원소를 바로 고르는 키.
const PICKS: [[KeyCode; 4]; 2] = [
    [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4],
    [KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9, KeyCode::Digit0],
];

/// 숫자 키패드는 2P 키의 다른 이름이다. 방향키와 함께 써도, 키패드만 써도 된다.
fn numpad(key: KeyCode) -> KeyCode {
    let action = match key {
        KeyCode::Numpad8 => 0,
        KeyCode::Numpad5 => 1,
        KeyCode::Numpad4 => 2,
        KeyCode::Numpad6 => 3,
        KeyCode::Numpad0 | KeyCode::NumpadEnter => 4,
        KeyCode::NumpadAdd => 5,
        KeyCode::Numpad1 => 6,
        KeyCode::Numpad2 => 7,
        KeyCode::Numpad3 => 8,
        KeyCode::Numpad7 => 9,
        KeyCode::NumpadSubtract => 10,
        KeyCode::Numpad9 => 11,
        KeyCode::NumpadMultiply => 12,
        KeyCode::NumpadDivide => 13,
        KeyCode::NumpadDecimal => return SHEETS[1],
        _ => return key,
    };
    KEYS[1][action]
}

/// 마우스가 1픽셀 움직일 때와 오른쪽 스틱을 끝까지 기울여 1초 동안 도는 각도(라디안).
const MOUSE: f32 = 0.0024;
const STICK: f32 = 2.9;
/// 능력치와 가방의 창을 여는 키. 컨트롤러는 Select다.
const SHEETS: [KeyCode; 2] = [KeyCode::KeyI, KeyCode::Equal];
/// 돌려 둔 화면을 앞으로 되돌리는 키. 가운데 버튼도 같다.
const CENTER: KeyCode = KeyCode::KeyC;

#[derive(Clone, Copy, PartialEq)]
enum Device {
    Keyboard(usize),
    Pad(GamepadId),
}

struct App {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    pads: Option<Gilrs>,
    #[cfg(feature = "steam")]
    steam: Option<steamworks::Client>,
    keys: HashSet<KeyCode>,
    /// 다음 틱에 돌릴 만큼 쌓인 마우스의 움직임(픽셀)과 눌린 버튼. 키보드를 쓰는 앞사람의 것이다.
    mouse: Vec2,
    clicks: HashSet<MouseButton>,
    quick: [Quick; 2],
    /// 마우스를 창에 붙들어 두었다.
    grabbed: bool,
    devices: [Option<Device>; 2],
    world: World,
    /// 움직이지 않는 배경과, 그 배경을 만든 층과 방.
    place: Place,
    room: Option<usize>,
    /// 이번 판에 불을 켠 이정표. 시험 방에서만 센다.
    camps: Vec<usize>,
    /// 확인용. `--shot`으로 지나간 틱과 `--press`로 누를 버튼.
    passed: u32,
    script: Option<Vec<(char, u32)>>,
    scenery: Vec<Instance>,
    /// 지금 방의 빛깔과 촛불. `scenery`와 함께 바뀐다.
    mood: hall::Mood,
    lamps: Vec<hall::Lamp>,
    casts: [Cast; 2],
    animators: [Animator; 2],
    /// 보스의 뼈대와, 지금 싸우는 보스의 동작.
    troupe: Troupe,
    puppet: Puppet,
    critters: Critters,
    folk: folk::Folk,
    lanterns: [lantern::Lantern; 2],
    /// 끝 층에서 두 사람의 손이 쥔 것.
    duos: [folk::duo::Duo; 2],
    links: links::Links,
    /// 두 사람이 입은 원소의 옷.
    forms: [Form; 2],
    /// 시작 화면의 성과 메뉴.
    front: Vec<Instance>,
    menu: Menu,
    /// 컨트롤러 화면. 떠 있는 동안에는 모든 버튼을 이 화면이 받는다.
    console: Option<Console>,
    /// 시작을 누른 장치와 그 뒤로 흐른 틱, 누른 시각. 성문 앞에 닿으면 그 장치가 1P가 된다.
    flight: Option<(Device, u32, f32)>,
    /// 시작 화면에서 패드의 막대가 기운 쪽.
    leaning: [i32; 2],
    demo: bool,
    /// 규칙이 멈춘 틱들과 그때마다 멈춰 있던 길이. 대화하는 동안에도 폭죽은 끝까지 터진다.
    held: Vec<(u32, u32)>,
    /// 시연과 시험 코스는 저장하지 않는다.
    slot: Option<save::Slot>,
    settings: Settings,
    sound: Option<Sound>,
    /// 메뉴에서 끝내기를 골랐다.
    quit: bool,
    started: Instant,
    /// 잃어버린 화면을 마지막으로 다시 만든 때.
    rebuilt: Instant,
    /// 마지막으로 저장할 것이 있는지 살핀 때.
    saved: Instant,
    last: Instant,
    pending: f32,
    stats: Stats,
    split: Split,
    /// 이야기에서 인물을 비추는 화면과, 그 화면으로 넘어간 정도.
    posed: Pose,
    stage: f32,
    /// 연출의 검은 띠가 들어온 정도.
    bars: f32,
    /// 상태판과 지도가 비켜난 정도. 첫 화면에서는 비켜나 있다가 들어온다.
    away: f32,
    /// 부딪친 순간의 멈칫과 흔들림.
    punch: punch::Punch,
    /// 연출로 규칙이 멈춘 채 흐른 틱. 물결과 불꽃은 그동안에도 이어진다.
    idle: u32,
}

struct Stats {
    since: Instant,
    frames: u32,
    ticks: u32,
    sim: Duration,
}

impl Stats {
    fn new() -> Self {
        Self { since: Instant::now(), frames: 0, ticks: 0, sim: Duration::ZERO }
    }
}

impl App {
    /// 시험 코스를 처음부터 다시 한다. 성에서는 저절로 안뜰로 돌아가고, 끝 층에서는 다시 보는 이름을 넘긴다.
    fn restart(&mut self) {
        if self.world.level.floor.is_some() {
            self.world.hasten();
            return;
        }
        let joined = self.world.players.each_ref().map(Option::is_some);
        self.world = World::new(level());
        self.animators = std::array::from_fn(|i| Animator::new(&self.casts[i]));
        for i in (0..2).filter(|&i| joined[i]) {
            self.world.join(i);
        }
    }

    /// 이름이 다 올라가면 기록을 남기고 시작 화면으로 돌아간다. 이어 하면 마지막으로 오르기 전의 마당이다.
    fn finish(&mut self) {
        let Some(save) = self.world.close() else { return };
        self.save();
        self.world = World::new(level());
        self.world.story = true;
        self.world.restore(&save);
        self.menu = Menu::new(Page::Main);
        self.devices = [None; 2];
    }

    /// 시작 화면이 떠 있는지. 아직 아무도 들어오지 않았다.
    fn waiting(&self) -> bool {
        self.world.players.iter().all(Option::is_none)
    }

    /// 이어 할 기록이 있는지.
    fn kept(&self) -> bool {
        self.slot.as_ref().is_some_and(|s| !s.is_empty())
    }

    /// 시작 화면의 메뉴를 움직인다. 시작을 누른 장치가 1P가 된다.
    fn choose(&mut self, key: Key, device: Device) {
        if self.flight.is_some() {
            return;
        }
        if let Some(sound) = &self.sound {
            sound.play(Effect::Select);
        }
        let sure = std::mem::take(&mut self.world.sure[0]);
        match self.menu.press(key, self.kept()) {
            Some(Wish::Start) => self.flight = Some((device, 0, self.started.elapsed().as_secs_f32())),
            Some(Wish::Over) if !sure => self.world.sure[0] = true,
            Some(Wish::Over) => {
                if self.slot.as_mut().is_some_and(save::Slot::clear) {
                    self.world = World::new(level());
                    self.world.story = true;
                    self.menu = Menu::new(Page::Main);
                    self.flight = Some((device, 0, self.started.elapsed().as_secs_f32()));
                }
            }
            Some(Wish::Set(choice, by)) => self.set(choice, by),
            Some(Wish::Turn(knob, by)) => {
                self.settings.graphics.change(knob, by);
                self.settings.store();
                if let Some(renderer) = &mut self.renderer {
                    renderer.follow(self.settings.graphics);
                }
            }
            Some(Wish::Lang(by)) => {
                self.settings.lang = (self.settings.lang as i32 + by).rem_euclid(lang::LANGS.len() as i32) as usize;
                lang::set(self.settings.lang);
                self.settings.store();
            }
            Some(Wish::Pads) => self.console = Some(Console::default()),
            Some(Wish::Quit) => self.quit = true,
            None => {}
        }
    }

    /// 컨트롤러 화면을 움직인다.
    fn turn(&mut self, key: Key) {
        let connected = self.pads.as_ref().is_some_and(|g| g.gamepads().any(|(_, pad)| pads::real(&pad)));
        let Some(console) = &mut self.console else { return };
        if let Some(sound) = &self.sound {
            sound.play(Effect::Select);
        }
        let old = self.settings.pad;
        if !console.press(key, &mut self.settings.pad, connected) {
            self.console = None;
            // 닫느라 누른 버튼이 밑에 있던 메뉴를 누르지 않게 한다.
            (0..2).for_each(|i| self.world.regrip(i));
        }
        self.rebound(old);
    }

    /// 컨트롤러 화면이 떠 있을 때 눌린 버튼.
    fn feel(&mut self, button: Button, code: gilrs::ev::Code) {
        let enters = self.enters(button, code);
        let Some(console) = &mut self.console else { return };
        let (bind, old) = (Bind::of(button, code), self.settings.pad);
        let (waiting, testing) = (console.waiting(), console.testing());
        console.take(bind, &mut self.settings.pad);
        self.rebound(old);
        let key = match button {
            _ if waiting => None,
            Button::DPadUp => Some(Key::Up),
            Button::DPadDown => Some(Key::Down),
            _ if testing => None,
            Button::East => Some(Key::Back),
            _ if enters => Some(Key::Yes),
            _ => None,
        };
        if let Some(key) = key {
            self.turn(key);
        }
    }

    /// 시작 화면과 빈자리에서 누르면 들어오는 버튼. 이름을 모르는 버튼뿐인 컨트롤러는 점프나 메뉴로 정한 버튼을 쓴다.
    fn enters(&self, button: Button, code: gilrs::ev::Code) -> bool {
        let raw = || Bind::of(button, code).is_some_and(|b| [Deed::Jump, Deed::Menu].iter().any(|&d| self.settings.pad.get(d) == b));
        matches!(button, Button::South | Button::Start) || button == Button::Unknown && raw()
    }

    fn rebound(&self, old: pads::Binds) {
        if self.settings.pad != old {
            self.settings.store();
        }
    }

    /// 컨트롤러 화면에 보일 것.
    fn connected(&self) -> Vec<Pad> {
        let all = self.pads.iter().flat_map(Gilrs::gamepads).filter(|(_, pad)| pads::real(pad));
        all.map(|(id, pad)| Pad::of(&pad, self.devices.iter().position(|d| *d == Some(Device::Pad(id))), &self.settings.pad)).collect()
    }

    fn set(&mut self, choice: Choice, by: i32) {
        self.settings.change(choice, by);
        self.settings.store();
        if choice == Choice::Screen {
            self.fit();
        }
    }

    fn save(&mut self) {
        if let Some(slot) = &mut self.slot
            && self.world.players.iter().any(Option::is_some)
        {
            slot.write(&self.world);
        }
    }

    /// 아직 배정되지 않은 장치에서 점프나 시작을 누르면 빈자리에 들어온다.
    fn join(&mut self, device: Device) {
        if self.demo || self.devices.contains(&Some(device)) {
            return;
        }
        if let Some(i) = self.devices.iter().position(Option::is_none) {
            // 1P 패드가 끊겼다 다시 연결된 경우 캐릭터는 그대로 있다.
            if self.world.players[i].is_some() {
                self.world.regrip(i);
            } else if self.world.menu.is_some() || self.world.talk.as_ref().is_some_and(|t| t.scene != Scene::Enter(Place::Roof)) {
                // 메뉴나 대화를 넘기려다 둘째 사람을 부르지 않게 한다.
                return;
            } else {
                self.world.sure[0] = false;
                self.world.join(i);
            }
            self.devices[i] = Some(device);
        }
    }

    fn pause(&mut self) {
        if !self.demo {
            // 아직 아무도 없어 멈출 수 없는 동안에는 시작 화면으로 돌아온다.
            self.flight = self.flight.filter(|f| f.1 >= door::FLIGHT);
            self.world.pause();
        }
    }

    fn poll_pads(&mut self) {
        while let Some(event) = self.pads.as_mut().and_then(Gilrs::next_event) {
            let device = Device::Pad(event.id);
            if let EventType::ButtonPressed(button, _) = event.event
                && self.pads.as_ref().is_some_and(|g| { let pad = g.gamepad(event.id); !pads::real(&pad) || Bind::echo(button, &pad) })
            {
                continue;
            }
            if self.console.is_some() {
                match event.event {
                    EventType::ButtonPressed(button, code) => {
                        self.feel(button, code);
                        continue;
                    }
                    EventType::AxisChanged(axis @ (Axis::LeftStickX | Axis::LeftStickY), v, _) => {
                        if let Some(key) = self.lean(usize::from(axis == Axis::LeftStickY), v)
                            && !self.console.as_ref().is_some_and(Console::waiting)
                        {
                            self.turn(key);
                        }
                        continue;
                    }
                    // 빠진 컨트롤러는 아래에서 늘 하던 대로 자리를 비운다.
                    _ => {}
                }
            }
            if self.waiting() && !self.demo {
                let key = match event.event {
                    EventType::ButtonPressed(Button::DPadUp, _) => Some(Key::Up),
                    EventType::ButtonPressed(Button::DPadDown, _) => Some(Key::Down),
                    EventType::ButtonPressed(Button::DPadLeft, _) => Some(Key::Left),
                    EventType::ButtonPressed(Button::DPadRight, _) => Some(Key::Right),
                    EventType::ButtonPressed(button, code) if self.enters(button, code) => Some(Key::Yes),
                    EventType::ButtonPressed(Button::East, _) => Some(Key::Back),
                    EventType::Disconnected if self.flight.is_some_and(|f| f.0 == device) => {
                        // 1P가 될 패드가 빠지면 시작 화면으로 돌아온다.
                        self.flight = None;
                        None
                    }
                    EventType::AxisChanged(axis @ (Axis::LeftStickX | Axis::LeftStickY), v, _) => self.lean(usize::from(axis == Axis::LeftStickY), v),
                    _ => None,
                };
                if let Some(key) = key {
                    self.choose(key, device);
                }
                continue;
            }
            match event.event {
                EventType::ButtonPressed(Button::Start, _) if self.world.finished.is_some() => self.restart(),
                EventType::ButtonPressed(button, code) if self.enters(button, code) => self.join(device),
                // 놀 때의 Select는 능력치 창을 여므로 메뉴를 연 뒤에만 나간다.
                EventType::ButtonPressed(Button::Select, _) if self.devices[1] == Some(device) && self.world.menu.is_some() && !self.world.sheet => {
                    self.devices[1] = None;
                    self.world.leave(1);
                }
                EventType::Disconnected if self.devices.contains(&Some(device)) => {
                    self.pause();
                    if self.devices[1] == Some(device) {
                        self.world.leave(1);
                    }
                    for slot in self.devices.iter_mut().filter(|d| **d == Some(device)) {
                        *slot = None;
                    }
                }
                _ => {}
            }
        }
    }

    /// 막대가 새로 기울 때만 한 칸 움직인다. 놓을 때 떨려도 다시 세지 않게 더 돌아와야 놓은 것으로 본다.
    fn lean(&mut self, axis: usize, v: f32) -> Option<Key> {
        let old = self.leaning[axis];
        let now = if v.abs() > 0.6 { v.signum() as i32 } else if v.abs() < 0.3 { 0 } else { old };
        self.leaning[axis] = now;
        let keys = [[Key::Left, Key::Right], [Key::Down, Key::Up]][axis];
        (now != old && now != 0).then(|| keys[usize::from(now > 0)])
    }

    fn input(&self, i: usize) -> Input {
        if let Some(script) = &self.script {
            let now = |c: char| script.iter().any(|&(key, at)| key == c && (at..at + 4).contains(&self.passed));
            return Input {
                special: now('s'),
                attack: now('a'),
                jump: now('j'),
                dash: now('d'),
                spell: now('q'),
                other: now('w'),
                menu: now('m'),
                sheet: now('i'),
                swap: now('b'),
                pick: ['1', '2', '3', '4'].iter().position(|&c| now(c)).map(|n| ELEMENTS[n]),
                ..Input::default()
            };
        }
        if self.demo {
            return self.world.bot(i);
        }
        if self.console.is_some() {
            return Input::default();
        }
        match self.devices[i] {
            Some(Device::Keyboard(set)) => {
                let [up, down, left, right, jump, roll, attack, special, dash, swap, menu, spell, next, other] =
                    KEYS[set].map(|k| self.keys.contains(&k));
                let axis = |plus, minus| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
                let menu = menu || self.keys.contains(&KeyCode::Escape);
                // 둘 다 키보드를 쓰면 마우스는 1P의 것이다.
                let mine = self.grabbed && self.devices.iter().position(|d| matches!(d, Some(Device::Keyboard(_)))) == Some(i);
                let click = |button| mine && self.clicks.contains(&button);
                Input {
                    stick: Vec2::new(axis(right, left), axis(up, down)),
                    look: if mine { Vec2::new(self.mouse.x, -self.mouse.y) * MOUSE } else { Vec2::ZERO },
                    center: mine && self.keys.contains(&CENTER) || click(MouseButton::Middle),
                    jump,
                    roll,
                    attack: attack || click(MouseButton::Left),
                    special: special || click(MouseButton::Right),
                    dash,
                    swap,
                    menu,
                    sheet: self.keys.contains(&SHEETS[set]),
                    spell,
                    next,
                    other,
                    pick: PICKS[set].iter().position(|k| self.keys.contains(k)).map(|n| ELEMENTS[n]),
                }
            }
            Some(Device::Pad(id)) => {
                let Some(pad) = self.pads.as_ref().and_then(|g| g.connected_gamepad(id)) else {
                    return Input::default();
                };
                let quick = &self.quick[i];
                // 원소를 고르느라 누른 버튼이 점프나 공격이 되지 않게 한다.
                let down = |deed| self.settings.pad.down(deed, &pad) && !quick.takes(self.settings.pad.get(deed));
                let look = Vec2::new(pad.value(Axis::RightStickX), pad.value(Axis::RightStickY));
                // 살짝 기울이면 천천히 돈다. 놓은 막대가 조금 치우쳐 있어도 돌지 않는다.
                let part = ((look.length() - 0.15) / 0.85).clamp(0.0, 1.0);
                Input {
                    stick: Vec2::new(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY)),
                    look: look.normalize_or_zero() * part * part * Vec2::new(1.0, 0.7) * STICK * DT,
                    center: self.settings.pad.free(Button::RightThumb) && pad.is_pressed(Button::RightThumb),
                    // 이 컨트롤러에 없는 버튼을 점프로 정했어도 메뉴에서 다시 바꿀 수 있어야 한다.
                    jump: down(Deed::Jump) || self.world.menu.is_some() && pad.is_pressed(Button::South),
                    roll: down(Deed::Roll),
                    attack: down(Deed::Attack),
                    special: down(Deed::Special),
                    dash: down(Deed::Dash),
                    swap: down(Deed::Swap),
                    menu: down(Deed::Menu),
                    sheet: pad.is_pressed(Button::Select),
                    spell: down(Deed::Spell),
                    next: quick.next,
                    other: down(Deed::Other),
                    pick: quick.pick,
                }
            }
            None => Input::default(),
        }
    }

    /// Steam 창을 열면 게임을 멈춘다.
    #[cfg(feature = "steam")]
    fn poll_steam(&mut self) {
        let mut opened = false;
        if let Some(steam) = &self.steam {
            steam.process_callbacks(|c| {
                opened |= matches!(c, steamworks::CallbackResult::GameOverlayActivated(o) if o.active);
            });
        }
        if opened {
            self.pause();
        }
    }

    fn frame(&mut self) {
        #[cfg(feature = "steam")]
        self.poll_steam();
        self.poll_pads();
        self.hold_mouse();
        let now = Instant::now();
        // 창을 옮기는 등 오래 멈춘 뒤에 한꺼번에 따라잡지 않는다.
        self.pending += (now - self.last).as_secs_f32().min(0.1);
        self.last = now;
        while self.pending >= DT {
            self.pending -= DT;
            self.tick();
            self.stats.ticks += 1;
        }
        self.stats.sim += now.elapsed();

        let t = self.pending / DT;
        let Some(screen) = &mut self.renderer else { return };
        self.folk.ready = screen.fetch(self.folk.wanted, false);
        let size = screen.size();
        let frame = self.scene(t, size);
        if let Some(renderer) = &mut self.renderer
            && !renderer.draw(&frame)
        {
            // 가려진 창에서 CPU를 낭비하지 않는다.
            std::thread::sleep(Duration::from_millis(10));
        }
        self.stats.frames += 1;
        if self.renderer.as_ref().is_some_and(|r| r.lost) && self.rebuilt.elapsed() > Duration::from_secs(1) {
            self.rebuilt = Instant::now();
            // 한 창에 표면을 둘 만들 수 없으므로 먼저 버린다.
            self.renderer = None;
            self.renderer = self.window.clone().map(|w| renderer(w, self.settings.graphics));
        }
        if cfg!(debug_assertions) {
            self.update_title();
        }
        if self.saved.elapsed() > Duration::from_secs(1) {
            self.saved = Instant::now();
            self.save();
        }
    }

    /// 키보드로 노는 동안에만 마우스를 창에 붙들고 감춘다. 메뉴와 대화에서는 놓아준다.
    fn hold_mouse(&mut self) {
        let Some(window) = &self.window else { return };
        let playing = !self.demo && self.console.is_none() && self.devices.iter().any(|d| matches!(d, Some(Device::Keyboard(_))));
        let want = playing && window.has_focus() && self.world.menu.is_none() && self.world.talk.is_none() && self.world.finished.is_none();
        if want != self.grabbed {
            // X11에는 제자리에 붙드는 방식이 없어 창 안에 가둔다.
            let mode = |mode| window.set_cursor_grab(mode).is_ok();
            self.grabbed = want && (mode(CursorGrabMode::Locked) || mode(CursorGrabMode::Confined));
            if !want {
                mode(CursorGrabMode::None);
            }
            window.set_cursor_visible(!self.grabbed);
            self.mouse = Vec2::ZERO;
            self.clicks.clear();
        }
    }

    /// 창을 설정에 맞춘다.
    fn fit(&self) {
        if let Some(window) = &self.window {
            window.set_fullscreen(self.settings.full.then_some(Fullscreen::Borderless(None)));
        }
    }

    /// 층이 바뀐 뒤 배경과 동작과 옷을 새로 맞춘다.
    fn arrive(&mut self) {
        (self.place, self.room) = (self.world.place(), summit::shown(&self.world));
        self.furnish();
        self.punch.clear();
        self.critters.clear();
        self.links.clear();
        self.animators = std::array::from_fn(|i| Animator::new(&self.casts[i]));
        self.forms = std::array::from_fn(|i| Form::wearing(self.world.worn(i)));
        // 새 층을 만드느라 멈칫한 만큼 문이 건너뛰지 않게 한다.
        self.last = Instant::now();
    }

    /// 시작 화면에서 성문 앞에 닿으면 어둠 속에서 놀이를 시작한다.
    fn fly(&mut self) {
        let Some((device, ticks, _)) = &mut self.flight else { return };
        *ticks += 1;
        let (device, ticks) = (*device, *ticks);
        if ticks == door::FLIGHT {
            self.join(device);
            // 예전 기록의 배경과 옷이 첫 화면에 남지 않게 한다. 들어온 뒤라야 어느 방인지 안다.
            self.arrive();
            self.world.unveil();
        }
        if ticks >= door::LANDED {
            self.flight = None;
        }
    }

    /// 규칙을 한 틱 진행하고 동작을 맞춘다.
    fn tick(&mut self) {
        self.finish();
        self.fly();
        for (quick, device) in self.quick.iter_mut().zip(self.devices) {
            let pad = match device {
                Some(Device::Pad(id)) => self.pads.as_ref().and_then(|g| g.connected_gamepad(id)),
                _ => None,
            };
            quick.read(pad.as_ref(), &self.settings.pad);
        }
        let input = [self.input(0), self.input(1)];
        if self.punch.hold(input) {
            return;
        }
        let input = self.punch.after(input);
        let before = Before::of(&self.world);
        self.world.calm = self.settings.calm;
        let tick = self.world.tick;
        let staged = self.staged(1.0).is_some();
        self.world.step(input);
        self.mouse = Vec2::ZERO;
        fx::hold(&mut self.held, tick, self.world.tick);
        self.idle += u32::from(self.world.tick == tick && self.world.paused() && self.world.menu.is_none());
        self.hear(&before);
        for (i, buzz) in self.punch.feel(&before, &self.world, self.settings.calm).into_iter().enumerate() {
            if let (Some(buzz), Some(Device::Pad(id))) = (buzz, self.devices[i]) {
                self.punch.buzz(i, id, self.pads.as_mut(), buzz);
            }
        }
        self.record(&before);
        for (choice, by) in std::mem::take(&mut self.world.wishes) {
            match choice {
                Choice::Quit => self.quit = true,
                Choice::Pads => self.console = Some(Console::default()),
                _ => self.set(choice, by),
            }
        }
        let cut = self.world.place() != self.place || summit::shown(&self.world) != self.room || self.staged(1.0).is_some() != staged && self.world.cuts();
        if self.world.place() != self.place {
            self.arrive();
        }
        if summit::shown(&self.world) != self.room {
            self.room = summit::shown(&self.world);
            self.punch.clear();
            self.furnish();
            self.last = Instant::now();
            // 화면이 덮인 사이에 바꿔, 밀던 공이 없는 방에서 미는 자세로 나오지 않게 한다.
            self.animators = std::array::from_fn(|i| Animator::new(&self.casts[i]));
        }
        self.arrange(cut);
        for (i, form) in self.forms.iter_mut().enumerate() {
            // 변신이 멈춘 동안 포효하던 자세로 굳지 않는다.
            self.animators[i].roar = None;
            // 새 옷은 진 보스를 다 비춘 다음에 갈아입는다.
            if self.world.falling().is_some() {
                continue;
            }
            let p = self.world.players[i].as_ref();
            let (dressing, morph) = p.map_or((false, 0), |p| (p.dressing(), p.morph));
            // 변신은 규칙과 함께 멈춘다.
            if self.world.paused() && (morph > 0 || self.world.menu.is_some()) {
                continue;
            }
            // 이야기하는 동안에는 규칙이 멈춰 있지만 어차피 서 있으므로 포효한다.
            let told = self.world.talk.is_some() && p.is_some_and(|p| p.active() && p.ground.is_some() && p.ride.is_none());
            let started = form.tick(self.world.worn(i), dressing, morph > 0 || told);
            // 맞아서 끊기면 자세만 푼다.
            self.animators[i].roar = form.roar().filter(|_| morph > 0 || told);
            if started && self.world.players[i].is_some() && let Some(sound) = &self.sound {
                sound.play(if form.quick() { Effect::Pick(form.now) } else { Effect::Element(form.now) });
            }
        }
        let won = self.world.finished.is_some();
        let talk = self.world.talk.is_some();
        let falling = self.world.falling();
        if !self.world.paused() || talk || falling.is_some() {
            // 대화하는 동안에도 숨 쉬고 몸짓한다.
            self.puppet.tick(&self.troupe, self.world.level.floor.as_ref().and_then(|f| f.boss.as_ref()), (talk, before.fell(&self.world).is_some_and(|n| fx::CHAIN.contains(&n))));
        }
        if self.world.menu.is_none() {
            // 문을 지나는 어두운 사이에 다음 방의 적을 세워 둔다.
            self.critters.tick(&self.world);
            self.folk.tick(&self.world);
            self.links.tick(&self.world);
        }
        // 문을 지나는 동안에는 규칙이 멈춰도 걷고, 이야기하거나 능력을 배우는 동안에는 땅에 선 채 숨 쉬고 기뻐한다.
        let paused = self.world.paused() && !self.world.strolling();
        let glad = self.world.cheering();
        // 줄 끊기는 소리에 두 등이 가물거리면 둘 다 무릎이 꺾인다. 막 깨어났을 때에도 아직 일어서지 않았다.
        let sag = self.world.bedside().is_some() || self.world.talk.as_ref().and_then(|t| t.hush()).is_some_and(|t| t >= SNAP) || self.world.faltering().is_some_and(|t| t >= 24);
        let passing = lantern::passing(&self.world);
        let rose = keep::cellar::rose(&self.world, &self.folk, 0.0);
        let mate = models::mate(&self.world);
        for (i, animator) in self.animators.iter_mut().enumerate() {
            animator.human = self.world.place().remade();
            animator.sag = sag;
            animator.sit = self.world.supping().is_some() || self.world.shade().is_some_and(|s| s.pose == sim::folk::Pose::Sit) && self.world.players[i].is_none();
            animator.give = passing.map_or([(Vec3::ZERO, 0.0); 2], |p| p.1[i]);
            if let Some((hand, _, much)) = rose.filter(|_| i == 0) {
                animator.give[0] = (hand, much);
            }
            animator.palms = None;
            if let Some((hands, palms)) = well::supper::hands(&self.world, i) {
                (animator.give, animator.palms) = (hands, Some(palms));
            }
            let summit = self.world.place() == Place::Summit;
            animator.slung = summit;
            let body = self.world.players[i].as_ref().or_else(|| mate.as_ref().filter(|m| m.0 == i).map(|m| &m.1));
            if let Some(p) = body.filter(|_| summit && self.world.menu.is_none()) {
                let down = summit::shown(&self.world) == Some(sim::summit::DOWN);
                let deed = if down { summit::stair::deed(&self.world, i) } else { summit::crane::deed(&self.world, i, self.lanterns[i].rim()) };
                self.duos[i].tick(animator, p, deed, i == 0 && (down || summit::crane::stiff(&self.world)));
            }
            if let Some((_, p)) = mate.as_ref().filter(|m| m.0 == i) {
                animator.tick(&self.casts[i], p, false, false);
            }
            if let Some(p) = &self.world.players[i] {
                if self.world.paused() {
                    // 멈추는 동안 막아 둔 쿨타임을 휘두른 것으로 세지 않는다. 문을 지나 걷는 동안에도 막혀 있다.
                    animator.cooldown = p.cooldown;
                }
                if paused && (talk || glad) && self.world.menu.is_none() && p.active() && p.ground.is_some() && p.ride.is_none() {
                    let mut still = p.clone();
                    still.vel = Vec3::ZERO;
                    animator.tick(&self.casts[i], &still, false, glad);
                    continue;
                }
                if paused {
                    continue;
                }
                // 상자는 1P만 든다.
                let carrying = i == 0 && self.world.level.crates.iter().any(|c| c.held);
                animator.tick(&self.casts[i], p, carrying, won);
            }
        }
        if self.world.menu.is_none() {
            let bodies: [Option<&sim::Player>; 2] = std::array::from_fn(|i| self.world.players[i].as_ref().or_else(|| mate.as_ref().filter(|m| m.0 == i).map(|m| &m.1)));
            for (k, lantern) in self.lanterns.iter_mut().enumerate() {
                // 마당에서 챙긴 덮개는 빈 걸이에 걸려 있다. 끝 층에서는 거중기의 일이 정한다.
                if self.world.place() != Place::Summit {
                    lantern.cover = (self.world.place() == Place::Well && self.world.cover(k) == Some(true)).then_some(0.0);
                }
                let who = lantern::wearer(&self.world, k).filter(|_| lantern::worn(&self.world));
                let Some((i, p)) = who.and_then(|i| Some((i, bodies[i]?))) else {
                    *lantern = lantern::Lantern::default();
                    continue;
                };
                let look = self.animators[i].look(&self.casts[i], 1.0);
                lantern.cover = (self.world.place() == Place::Summit).then(|| summit::crane::cover(&self.world, i));
                lantern.held = passing.map(|p| p.0[k]);
                lantern.tick((i, k), &self.casts[i].kid, models::posture(&self.world, (i, p), 1.0, &look), &look);
                if let Some((i, p)) = lantern::carrier(&self.world, k).filter(|_| lantern.cover.is_some()).and_then(|i| Some((i, bodies[i]?))) {
                    let look = self.animators[i].look(&self.casts[i], 1.0);
                    lantern.sling((i, k), &self.casts[i].kid, models::posture(&self.world, (i, p), 1.0, &look), &look);
                }
            }
        }
    }

    /// 연출이 비추는 화면. `t`는 두 틱 사이의 위치다.
    fn staged(&self, t: f32) -> Option<Pose> {
        // 마지막 싸움이 끝난 뒤에는 이름이 다 올라갈 때까지 공주와 꼬마 구름을 비춘다.
        if self.rescued() {
            return Some(if self.world.place() == Place::Summit { summit::ending(self.world.finished.map_or(0.0, |f| self.world.since(f)) + (t - 1.0) * DT, self.settings.calm) } else { heart::ENDING_VIEW });
        }
        self.world.cinema(t)
    }

    fn rescued(&self) -> bool {
        self.world.finished.is_some() && self.world.place().last()
    }

    /// 화면을 나누는 선과 이야기의 화면을 한 틱 옮긴다. `cut`이면 어두운 사이라 곧바로 바꾼다.
    fn arrange(&mut self, cut: bool) {
        let staged = self.staged(1.0);
        let two = self.world.players.iter().all(Option::is_some) && !self.world.one_screen && staged.is_none();
        if cut || self.split.open == 0.0 {
            self.split.stacked = self.world.stacked();
        }
        // 흔들림이 적은 설정에서는 놀이 중에 화면이 합쳐지고 나뉘는 것도 자른다.
        let snap = cut || self.settings.calm && self.stage == 0.0 && self.world.players.iter().all(Option::is_some);
        let rate = if snap { 1.0 } else { DT / 0.5 };
        let go = |now: f32, on: bool| now + (f32::from(on) - now).clamp(-rate, rate);
        self.split.open = go(self.split.open, two);
        let step = |now: f32, on: bool, ticks: u32| if cut { f32::from(on) } else { now + (f32::from(on) - now).clamp(-1.0 / ticks as f32, 1.0 / ticks as f32) };
        self.stage = step(self.stage, staged.is_some(), sim::cinema::BACK);
        self.posed = staged.unwrap_or(self.posed);
        self.bars = step(self.bars, staged.is_some() && !self.rescued(), 16);
        self.away = step(self.away, self.world.revealing(), 22);
    }

    fn hear(&self, before: &Before) {
        let Some(sound) = &self.sound else { return };
        // 귀는 크기를 곱으로 느끼므로 제곱해야 단계가 고르게 들린다.
        let loud = |level: i32| (level as f32 / settings::STEPS as f32).powi(2);
        sound.volume(loud(self.settings.music), loud(self.settings.effects));
        // 볕뉘의 등이 바닥에 구르는 동안에는 곡이 끊겨 바람과 구르는 소리만 남는다.
        // 꼭대기에는 바람과 밧줄 소리뿐이다. 곡은 이름이 올라갈 때 돌아온다.
        let still = byeotnwi::hush(&self.world) || self.world.place() == Place::Summit && self.world.finished.is_none();
        sound.music(Some(track(&self.world)).filter(|_| !still), byeotnwi::tools(&self.world));
        // 종탑의 종은 모두 입이 묶였다. 첫 종소리는 당목이 종 기둥에 박힐 때 난다.
        let dumb = self.world.place() == Place::Belfry && !self.world.level.floor.as_ref().is_some_and(|f| f.belfry.rung);
        effects(before, &self.world).into_iter().for_each(|effect| sound.play(if dumb { sound::dull(effect) } else { effect }));
    }

    /// 그릴 것을 모은다. `t`는 두 틱 사이의 위치다.
    fn scene(&self, t: f32, size: Vec2) -> Frame {
        // 대화나 메뉴나 방 문으로 멈춘 동안 두 틱 사이를 오가며 떨리지 않게 한다.
        let shaking = t;
        let t = if self.punch.still { 1.0 } else { t };
        let between = t;
        let t = if self.world.paused() { 1.0 } else { t };
        // 카메라는 멈춘 동안에도 움직일 수 있다.
        let look = |i: usize| self.world.prev_cameras[i].pose().lerp(self.world.cameras[i].pose(), between);
        let Some(first) = (0..2).find(|&i| self.world.players[i].is_some()) else { return self.front(between, size) };
        // 혼자면 전체 화면, 둘이면 1P가 왼쪽이나 위쪽 화면을 쓴다. 나간 2P의 화면은 다 닫힐 때까지 비춘다.
        let split = Split { open: if first == 0 { smooth(self.split.open) } else { 0.0 }, ..self.split };
        let rects = view_rects(size, split);
        let poses = [look(first).lerp(self.staged(between).unwrap_or(self.posed), smooth(self.stage)), look(1)];
        let alone = rects.len() == 1;
        let body = |i: usize| self.world.players[i].as_ref().map(|p| p.pos);
        let poses = [0, 1].map(|n| { let i = if alone { first } else { n }; self.punch.shaken(poses[n], (i, alone), body(i), shaking) });
        let views: Vec<_> = poses.into_iter().zip(rects).map(|(pose, rect)| (if split.stacked { flatten(pose, rect.1) } else { pose }, rect)).collect();
        // 연출의 눈은 가리는 것을 비켜 서므로 벽을 비우지 않는다. 음수면 그 정도다.
        let seen = |i: usize, p: &sim::Player| (p.prev_pos.lerp(p.pos, t) + Vec3::Y * 0.2).extend(if self.stage == 0.0 { 1.0 + self.world.cameras[i].veil() } else { -self.bars });
        // 셋째는 너새나 당목이다. 돌단과 탑과 기둥이 그 몸을 가리지 않게 사람보다 넓게 비운다.
        let rival = self.world.level.floor.as_ref().and_then(|f| f.fighting()).filter(|b| matches!(b.kind, Place::Roof | Place::Belfry) && self.stage == 0.0);
        let mut heroes: [Vec4; 3] = std::array::from_fn(|i| match self.world.players.get(i) {
            Some(p) => p.as_ref().map_or(Vec4::ZERO, |p| seen(i, p)),
            None => rival.map_or(Vec4::ZERO, |b| b.prev_pos.lerp(b.pos, t).extend(1.6)),
        });
        if first == 1 && views.len() == 1 {
            heroes.swap(0, 1);
        }
        if belfry::dial::bursting(&self.world) {
            // 종이 터지는 순간에는 기둥을 비우지 않는다.
            heroes.iter_mut().for_each(|h| h.w = 0.0);
        }
        // 연출이 이어지는 동안에는 두 틱 사이도 흐른다.
        let idle = (self.idle as f32 + if self.world.menu.is_none() { between - t } else { 0.0 }) * DT;
        let time = (self.world.tick as f32 + t) * DT + idle;
        let mut instances = self.scenery.clone();
        let (actors, mut bones) = models::actors(&self.world, t, &self.casts, &self.animators, &self.forms, (&self.troupe, &self.puppet), (&self.critters, &self.folk, &self.links, &self.lanterns), (&self.held, idle));
        instances.extend(actors);
        if self.rescued() && self.world.place() == Place::Throne {
            // 대화로 규칙이 멈춰도 둘은 움직인다. 웃는 말이 오갈 때와 대화가 끝난 뒤에만 웃으며 손을 흔든다.
            let glad = self.world.talk.as_ref().is_none_or(|t| matches!(t.line().mood, Mood::Happy | Mood::Sly | Mood::Eased));
            heart::ending(&mut Stage { out: &mut instances, bones: &mut bones }, &self.troupe, self.started.elapsed().as_secs_f32(), glad);
        }
        let veil = self.veil(between);
        if veil.is_some_and(|v| v.opaque()) {
            // 막에 다 덮인 장면은 그리지 않는다.
            instances.clear();
        }
        let mut lamps = self.lamps.clone();
        lamps.extend(self.folk.lights(t));
        lamps.extend(belfry::dial::lights(&self.world, t));
        lamps.extend(belfry::scale::lights(&self.world, t));
        lamps.extend(belfry::lodge::lights(&self.world));
        if self.folk.ready[shapes::LAMPS] {
            lamps.extend(lantern::lights(&self.lanterns, t, [0, 1].map(|k| self.world.wick(k))));
        }
        // 반투명한 것은 순서를 지켜 맨 뒤에, 나머지는 도형끼리 모아서 그린다.
        instances.sort_by_key(Instance::order);
        if self.world.place() == Place::Well {
            well::behind(&mut instances, &views.iter().map(|v| v.0.eye).collect::<Vec<_>>());
        }
        let mut ui = Ui::new(size);
        let beasts = std::array::from_fn(|i| self.animators[i].look(&self.casts[i], t).beast);
        let screen = hud::Screen {
            settings: &self.settings,
            worn: self.forms.each_ref().map(Form::shown),
            bars: smooth(self.bars),
            away: smooth(self.away),
            held: &self.held,
            clear: 1.0 - veil.map_or(0.0, |v| v.cloudy()),
        };
        let under = hud::draw(&mut ui, &self.world, &views, split, t, self.devices, beasts, screen);
        if let Some(console) = &self.console {
            pads::draw(&mut ui, console, &self.settings.pad, &self.connected(), true, self.started.elapsed().as_secs_f32());
        }
        let mut mood = self.mood.at(time, self.settings.calm, self.world.menu.is_some());
        well::daylight(&self.world, t, &mut mood, &mut lamps);
        belfry::gloom(&self.world, t, &mut mood);
        belfry::drum::glow(&self.world, t, &mut mood, &mut lamps);
        belfry::porch::glow(&self.world, t, &mut mood, &mut lamps);
        glass::mood(&self.world, t, &mut mood, &mut lamps);
        keep::mood(&self.world, t, &mut mood, &mut lamps);
        steeple::mood(&self.world, t, &mut mood, &mut lamps);
        summit::mood(&self.world, t, &mut mood, &mut lamps);
        Frame { veil, under, views, heroes, instances, bones, ui: ui.quads, time, sky: models::sky(&self.world.level, summit::shown(&self.world), self.settings.calm), mood, lamps }
    }

    /// 지금 방의 배경과 빛을 새로 만든다.
    fn furnish(&mut self) {
        let room = summit::shown(&self.world);
        self.scenery = models::scenery(&self.world.level, room);
        self.world.clutter = models::clutter(&self.scenery);
        self.mood = hall::mood(&self.world.level, room);
        self.lamps = hall::lamps(&self.scenery, models::hex(self.world.level.floor.as_ref().map_or(0xffb052, |f| hall::candle(f))));
    }

    /// 장면을 바꾸는 동안 화면을 덮는 것.
    fn veil(&self, t: f32) -> Option<Veil> {
        self.cover(t).map(|v| v.at(self.started.elapsed().as_secs_f32()))
    }

    fn cover(&self, t: f32) -> Option<Veil> {
        let calm = self.settings.calm;
        let gate = self.world.curtain().map(|c| door::gate(&c, t, calm));
        if let Some((_, ticks, _)) = self.flight {
            return Some(door::flight(ticks as f32 - 1.0 + t, self.world.place(), gate, calm));
        }
        gate
    }

    /// 시작 화면. 아직 아무도 들어오지 않았다.
    fn front(&self, t: f32, size: Vec2) -> Frame {
        let time = self.started.elapsed().as_secs_f32();
        let calm = self.settings.calm;
        let flown = self.flight.map(|f| (f.1 as f32 - 1.0 + t).max(0.0));
        let pose = title::view(time, size);
        let views = vec![(flown.filter(|_| !calm).map_or(pose, |now| title::dive(pose, now)), (Vec2::ZERO, size))];
        let mut instances = self.front.clone();
        title::alive(&mut instances, time);
        instances.sort_by_key(Instance::order);
        let mut ui = Ui::new(size);
        front::draw(&mut ui, &self.menu, &self.settings, self.kept(), self.world.sure[0], self.slot.as_ref().and_then(|s| s.aside.as_deref()), time);
        if let Some(console) = &self.console {
            pads::draw(&mut ui, console, &self.settings.pad, &self.connected(), false, time);
        }
        ui.fade(1.0 - flown.map_or(0.0, |now| (now / 14.0).min(1.0)));
        Frame { veil: self.veil(t), under: ui.quads.len(), views, heroes: [Vec4::ZERO; 3], instances, bones: vec![], ui: ui.quads, time, sky: Sky::Weather, mood: title::mood(), lamps: title::lamps() }
    }

    /// 시험 방에서 이정표에 처음 닿거나 끝냈을 때 터미널에 한 줄을 남긴다. 시험 플레이의 기록이다.
    fn record(&mut self, before: &Before) {
        let Some(floor) = self.world.level.floor.as_ref().filter(|_| self.world.trial()) else { return };
        if before.finished && self.world.finished.is_none() {
            self.camps.clear();
        }
        let new = floor.camp.filter(|c| !self.camps.contains(c));
        let what = match new {
            _ if self.world.finished.is_some() && !before.finished => "끝".to_owned(), // 번역 안 함
            Some(camp) => format!("이정표 {}", camp + 1), // 번역 안 함
            None => return,
        };
        self.camps.extend(new);
        let people: Vec<&str> = [(0, "1P"), (1, "2P")].into_iter().filter(|p| self.world.players[p.0].is_some()).map(|p| p.1).collect();
        println!("{what}  {:.1}초  떨어짐 {}  {}", self.world.time() as f32 * DT, self.world.falls, people.join(" "));
    }

    fn shoot(&mut self, ticks: &str) {
        // 확인용. `--bench=60`: 2560×1440으로 그 틱을 60번씩 그려 걸린 시간만 적는다.
        let bench: Option<usize> = std::env::args().find_map(|a| a.strip_prefix("--bench=")?.parse().ok());
        let option = |name: &str| std::env::args().find_map(|a| a.strip_prefix(name).map(str::to_owned));
        let number = |t: &str| t.parse::<u32>().expect("--shot에는 틱 번호를 적어 주세요");
        // 확인용. `--size=2100x900`: 그 크기로 찍는다. `--go=Clock`: 20틱에 그 층이나 상점으로 떠난다. 지금 있는 층에 `:3`을 붙이면 3번 방 문으로 들어간다. `--go=Start`: 시작을 누른다.
        let size = option("--size=").map_or(if bench.is_some() { [2560, 1440] } else { [1280, 720] }, |s| { let (x, y) = s.split_once('x').expect("--size에는 가로x세로를 적어 주세요"); [x, y].map(number) });
        let go = option("--go=");
        // 확인용. `--puppet=2,0,-14,240,30,9,0.2`: 지금 층의 보스를 발자리(x,y,z)에 세워 몸을 왼쪽으로 돌리고(도), 앞에서 그의 오른쪽으로 돈 각도와 거리와 원점에서 잰 높이에서 본다.
        let puppet = option("--puppet=").map(|p| -> [f32; 7] { p.split(',').map(|v| v.parse().ok()).collect::<Option<Vec<_>>>().and_then(|v| v.try_into().ok()).expect("--puppet에는 x,y,z,몸,눈,거리,높이를 적어 주세요") });
        // 확인용. `--near=1,150,2.5,0.2`: 2P(0은 1P, 2부터는 서 있는 식구들)를 그의 앞에서 오른쪽으로 돈 각도, 거리, 발에서 잰 높이에서 본다.
        let near = option("--near=").map(|p| -> [f32; 4] { p.split(',').map(|v| v.parse().ok()).collect::<Option<Vec<_>>>().and_then(|v| v.try_into().ok()).expect("--near에는 누구,각도,거리,높이를 적어 주세요") });
        let mut renderer = Renderer::new(None, size[0], size[1], &hud::pictures(), self.settings.graphics);
        let mut passed = 0u32;
        // 확인용. `--shot=talk`: 층을 떠날 때까지 말마다 막 꺼냈을 때와 다 말했을 때를, 말이 없는 동안에는 45틱마다 찍는다.
        let (chat, here) = (ticks == "talk", self.world.place());
        let ticks = if chat { "1-30000" } else { ticks };
        let all = ticks.split(',').flat_map(|t| { let (from, to) = t.split_once('-').unwrap_or((t, t)); number(from)..=number(to) });
        for tick in all {
            // 대화 중에는 `world.tick`이 멈추므로 여기서 따로 센다.
            while passed < tick {
                self.passed = passed;
                if let Some(go) = go.as_ref().filter(|_| passed == 20) {
                    let (go, door) = go.split_once(':').unwrap_or((go, "0"));
                    match PLACES.into_iter().chain([Place::Rooms, Place::Shop]).find(|p| format!("{p:?}") == go) {
                        Some(place) => {
                            (self.world.story, self.world.talk) = (false, None);
                            self.world.depart(place, number(door) as usize);
                        }
                        None => self.flight = Some((Device::Keyboard(0), 0, self.started.elapsed().as_secs_f32())),
                    }
                }
                self.tick();
                passed += 1;
            }
            if chat {
                if self.world.place() != here {
                    return;
                }
                let Some(talk) = self.world.talk.as_ref().filter(|t| if t.wait > 0 { t.wait % 45 == 20 } else { t.age == 12 || t.typed() && !t.over() && t.ticks < t.line().text.chars().count() as u32 * 2 + 1 }) else { continue };
                println!("{tick}: {:?} {}째 {:?}", talk.scene, talk.at(), talk.line().who);
            }
            // 배경의 시각도 틱을 따라야 같은 틱이 같은 그림이 된다.
            self.started = Instant::now() - Duration::from_secs_f32(tick as f32 * DT);
            self.folk.ready = renderer.fetch(self.folk.wanted, true);
            let mut frame = self.scene(1.0, renderer.size());
            if let Some([x, y, z, body, side, far, high]) = puppet {
                let turn = Quat::from_rotation_y(body.to_radians());
                let b = sim::boss::Boss { facing: turn * Vec3::NEG_Z, ..sim::boss::Boss::new(self.world.place(), Vec3::new(x, y + 1.8, z), 1.0, 1.0) };
                self.troupe.still(&mut Stage { out: &mut frame.instances, bones: &mut frame.bones }, &b, b.pos, frame.time);
                frame.instances.sort_by_key(Instance::order);
                let target = b.pos + Vec3::Y * high;
                let eye = target + turn * Quat::from_rotation_y(-side.to_radians()) * Vec3::NEG_Z * far;
                frame.views = vec![(Pose::new(eye, target), (Vec2::ZERO, renderer.size()))];
                (frame.heroes, frame.under) = ([Vec4::ZERO; 3], 0);
                frame.ui.clear();
            }
            if let Some([who, side, far, high]) = near {
                let who = who as usize;
                let (feet, facing) = self.world.players.get(who).map_or_else(
                    || self.world.folk.get(who - 2).map(|s| (s.feet, s.facing)),
                    |p| p.as_ref().map(|p| (p.pos - Vec3::Y * sim::RADIUS, p.facing)),
                ).expect("--near에 적은 사람이 없습니다");
                println!("발자리 {feet:.2}, 보는 쪽 {facing:.2}");
                let target = feet + Vec3::Y * high;
                let eye = target + Quat::from_rotation_y(-side.to_radians()) * facing.with_y(0.0).normalize_or(Vec3::NEG_Z) * far;
                frame.views = vec![(Pose::new(eye, target), (Vec2::ZERO, renderer.size()))];
                frame.ui.clear();
            }
            if let Some(times) = bench {
                println!("{tick}: 도형 {}개, 한 장에 {:.2}ms", frame.instances.len(), renderer.bench(&frame, times));
                continue;
            }
            let path = format!("shot-{tick}.png");
            let start = Instant::now();
            let picture = renderer.capture(&frame);
            let took = start.elapsed().as_secs_f32() * 1000.0;
            picture.save(&path).expect("그림을 저장할 수 없습니다");
            println!("{path}: 도형 {}개, 읽어 오기까지 {took:.1}ms", frame.instances.len());
        }
    }

    /// 지금 있는 방을 떠날 때까지 고르게 `count`장을 뽑아 film.png 한 장에 붙인다. 왼쪽 위부터 읽는다.
    fn film(&mut self, count: usize) {
        const CELL: [u32; 2] = [640, 360];
        const COLUMNS: u32 = 4;
        let mut renderer = Renderer::new(None, 1280, 720, &hud::pictures(), self.settings.graphics);
        let start = (self.world.place(), self.world.room());
        let (mut shots, mut every): (Vec<(u32, image::RgbaImage)>, u32) = (vec![], 16);
        // 길을 잃은 봇은 5분에서 그친다.
        for tick in 0..18000 {
            self.passed = tick;
            self.tick();
            if (self.world.place(), self.world.room()) != start || self.world.finished.is_some() {
                break;
            }
            if tick % every != 0 || self.world.curtain().is_some() {
                continue;
            }
            self.started = Instant::now() - Duration::from_secs_f32(tick as f32 * DT);
            self.folk.ready = renderer.fetch(self.folk.wanted, true);
            let picture = renderer.capture(&self.scene(1.0, renderer.size()));
            shots.push((tick + 1, image::imageops::thumbnail(&picture, CELL[0], CELL[1])));
            if shots.len() > count * 4 {
                every *= 2;
                shots.retain(|s| (s.0 - 1) % every == 0);
            }
        }
        let count = count.min(shots.len());
        let mut sheet = image::RgbaImage::new(CELL[0] * COLUMNS, CELL[1] * (count as u32).div_ceil(COLUMNS));
        for n in 0..count {
            let (tick, picture) = &shots[n * (shots.len() - 1) / (count - 1).max(1)];
            let (column, row) = (n as u32 % COLUMNS, n as u32 / COLUMNS);
            image::imageops::replace(&mut sheet, picture, (column * CELL[0]) as i64, (row * CELL[1]) as i64);
            print!("{tick}{}", if column == COLUMNS - 1 || n == count - 1 { "\n" } else { " " });
        }
        sheet.save("film.png").expect("그림을 저장할 수 없습니다");
    }

    fn update_title(&mut self) {
        let elapsed = self.stats.since.elapsed().as_secs_f32();
        if elapsed < 0.5 {
            return;
        }
        let mut title = match self.world.finished {
            Some(tick) => fill("완주! {0}초", &[&format!("{:.1}", tick as f32 * DT)]),
            None if self.world.players[0].is_none() => tr(hud::TITLE).into(),
            None => fill("{0}초", &[&format!("{:.1}", self.world.time() as f32 * DT)]),
        };
        for (i, p) in self.world.players.iter().enumerate() {
            if let Some(p) = p {
                title += &format!(" | {}P {:.1} m/s", i + 1, p.speed());
            }
        }
        let sim_ms = self.stats.sim.as_secs_f32() * 1000.0 / self.stats.ticks.max(1) as f32;
        title += &format!(" | {:.0} fps | sim {sim_ms:.2} ms", self.stats.frames as f32 / elapsed);
        if let Some(window) = &self.window {
            window.set_title(&title);
        }
        self.stats = Stats::new();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes().with_title(tr(hud::TITLE)).with_window_icon(icon()).with_inner_size(LogicalSize::new(1280, 720));
        let window = Arc::new(event_loop.create_window(attributes).expect("창을 만들 수 없습니다"));
        self.renderer = Some(renderer(window.clone(), self.settings.graphics));
        self.window = Some(window);
        self.fit();
        self.last = Instant::now();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
            }
            // 창을 벗어난 사이에 뗀 키는 알 수 없으므로 모두 뗀 것으로 본다.
            WindowEvent::Focused(false) => {
                self.keys.clear();
                self.clicks.clear();
                self.pause();
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if state == ElementState::Pressed && self.grabbed {
                    self.clicks.insert(button);
                } else {
                    self.clicks.remove(&button);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(key) = event.physical_key else { return };
                let key = numpad(key);
                if event.state == ElementState::Released {
                    self.keys.remove(&key);
                    return;
                }
                if event.repeat {
                    return;
                }
                self.keys.insert(key);
                if self.waiting() && !self.demo || self.console.is_some() {
                    let pressed = |i: usize| KEYS.iter().position(|keys| keys[i] == key);
                    let found = [Key::Up, Key::Down, Key::Left, Key::Right, Key::Yes].into_iter().enumerate().find_map(|(i, key)| Some((key, pressed(i)?)));
                    if let Some((key, set)) = found.or((key == KeyCode::Escape).then_some((Key::Back, 0))) {
                        if self.console.is_some() { self.turn(key) } else { self.choose(key, Device::Keyboard(set)) }
                    }
                    return;
                }
                match key {
                    // 놀고 있을 때는 메뉴를 연다. 패드만 쓰고 있으면 키보드에는 메뉴가 없다.
                    KeyCode::Escape if self.demo || !self.devices.iter().any(|d| matches!(d, Some(Device::Keyboard(_)))) => {
                        event_loop.exit();
                    }
                    KeyCode::KeyR if self.world.finished.is_some() => self.restart(),
                    KeyCode::Delete if matches!(self.devices[1], Some(Device::Keyboard(_))) => {
                        self.devices[1] = None;
                        self.world.leave(1);
                    }
                    _ => {
                        if let Some(set) = KEYS.iter().position(|keys| keys[4] == key) {
                            self.join(Device::Keyboard(set));
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                self.frame();
                if self.quit {
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (x, y) } = event
            && self.grabbed
        {
            self.mouse += Vec2::new(x as f32, y as f32);
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn renderer(window: Arc<Window>, graphics: Graphics) -> Renderer {
    let size = window.inner_size();
    Renderer::new(Some(window), size.width, size.height, &hud::pictures(), graphics)
}

fn icon() -> Option<Icon> {
    let face = image::load_from_memory(hud::pictures()[hud::CAT]).ok()?.into_rgba8();
    let (width, height) = face.dimensions();
    Icon::from_rgba(face.into_raw(), width, height).ok()
}

/// 멈춘 까닭을 남긴다. Steam에서 켜면 오류를 적을 터미널이 없다.
fn report(info: &std::panic::PanicHookInfo) {
    let text = fill("게임을 계속할 수 없습니다. 그래픽 드라이버를 새로 설치하면 해결되기도 합니다.\n\n{0}", &[&info]);
    if let Some(folder) = save::folder() {
        _ = save::replace(&folder.join("crash.txt"), &text);
    }
    // 소리 스레드가 멈춰도 게임은 이어지므로 창을 띄우지 않는다.
    #[cfg(windows)]
    if std::thread::current().name() == Some("main") {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (text, title) = (wide(&text), wide(tr(hud::TITLE)));
        // SAFETY: 두 글은 0으로 끝나고 창이 닫힐 때까지 살아 있다.
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
    }
}

/// 소리로 알릴 변화를 찾으려고 틱 전에 적어 두는 것.
struct Before {
    place: Place,
    tick: u32,
    players: [Option<Player>; 2],
    menu: Option<[usize; 2]>,
    sheet: bool,
    bag: [Option<usize>; 2],
    finished: bool,
    fighting: bool,
    falling: Option<u32>,
    /// 깨어 있는 적. 차례는 `Level::enemies`와 같다.
    foes: Vec<bool>,
    /// 켜진 스위치와 움직인 문의 수.
    switches: usize,
    gates: usize,
    /// 문마다 열린 정도.
    swung: Vec<f32>,
}

impl Before {
    fn of(world: &World) -> Self {
        let floor = world.level.floor.as_ref();
        // 다락의 뭉치와 부벽의 큰 돛은 밧줄과 나무라, 쇠사슬 문의 소리 대신 저마다의 소리가 난다.
        let hemp = |group: usize| world.place() == Place::Roof && matches!(group, sim::roof::loft::BALE | sim::roof::loft::LIFT | sim::roof::flyer::GREAT);
        Self {
            place: world.place(),
            tick: world.tick,
            players: world.players.clone(),
            menu: world.menu,
            sheet: world.sheet,
            bag: world.bag,
            finished: world.finished.is_some(),
            fighting: floor.is_some_and(|f| f.fighting().is_some()),
            falling: world.falling(),
            foes: world.level.enemies.iter().map(|e| e.alive).collect(),
            switches: world.level.switches.iter().filter(|s| s.on_until > world.tick && !hemp(s.group)).count(),
            gates: world.level.gates.iter().filter(|g| g.t > 0.0 && !hemp(g.group)).count(),
            swung: world.level.gates.iter().map(|g| g.t).collect(),
        }
    }

    /// 그 뒤로 끝까지 가서 부딪친 문의 자리.
    fn stops<'a>(&'a self, world: &'a World) -> impl Iterator<Item = Vec3> + 'a {
        world.level.gates.iter().zip(&self.swung).filter_map(|(g, &t)| Some(links::stopped(world, g, t)?.0))
    }

    /// 진 보스를 비추는 틱이 이번에 새로 지났으면 그 틱. 비추다가 메뉴를 열면 같은 틱에 머무르므로 다시 세지 않는다.
    fn fell(&self, world: &World) -> Option<u32> {
        world.falling().filter(|_| self.falling != world.falling())
    }

    /// 이번 틱에 쓰러져 흩어진 적의 자리. 방울에 갇혀 잠든 적은 세지 않는다.
    fn slain(&self, world: &World) -> Option<Vec3> {
        world.level.enemies.iter().zip(&self.foes).find(|(e, was)| **was && !e.alive && e.ball.is_none()).map(|(e, _)| e.pos)
    }
}

fn track(world: &World) -> Track {
    let fighting = world.level.floor.as_ref().is_some_and(|f| f.fighting().is_some());
    match world.place() {
        _ if world.players.iter().all(Option::is_none) => Track::Title,
        Place::Throne | Place::Summit if world.finished.is_some() => Track::Ending,
        Place::Heart | Place::Throne if fighting => Track::Finale,
        // 첫 종이 울린 뒤로는 음악에도 종이 든다. 주제가 종과 함께 돌아오는 곡이다.
        Place::Belfry if fighting && world.level.floor.as_ref().is_some_and(|f| f.belfry.rung) => Track::Finale,
        _ if fighting => Track::Boss,
        Place::Hub | Place::Shop => Track::Hub,
        Place::Garden | Place::Rooms | Place::Roof | Place::Well | Place::Belfry => Track::Garden,
        Place::Clock => Track::Clock,
        Place::Glass if world.room() != Some(sim::glass::STAGE) => Track::Garden,
        Place::Crystal | Place::Glass => Track::Crystal,
        Place::Heart | Place::Throne | Place::Keep | Place::Steeple | Place::Summit => Track::Heart,
    }
}

/// 너새의 말이 끊긴 뒤 줄 끊기는 소리가 들리는 틱.
const SNAP: u32 = 40;

fn effects(before: &Before, world: &World) -> Vec<Effect> {
    let now = Before::of(world);
    let mut heard = vec![];
    if let Some(c) = world.curtain() {
        // 켜지는 문장, 풀리는 빗장, 삐걱이며 열리는 문의 차례다.
        let b = c.beats;
        let beats = [(b.swap + 2, Effect::Portal), (b.open - 4, Effect::Switch), (b.open + 1, Effect::Creak)];
        heard.extend(beats.into_iter().filter(|(at, _)| c.before < *at && *at <= c.ticks).map(|b| b.1));
    } else if now.place != before.place {
        heard.push(Effect::Portal);
    }
    if now.place != before.place {
        return heard;
    }
    if let Some(talk) = world.talk.as_ref().filter(|t| t.ticks % 6 == 1 && !t.typed()) {
        heard.push(Effect::Talk(match talk.line().who {
            Speaker::One => 0,
            Speaker::Two => 1,
            Speaker::Keeper => 2,
            // 두건을 써도 벗어도, 싸울 때도 같은 목소리다.
            Speaker::Shadow | Speaker::Boss(Place::Heart) => 3,
            Speaker::Princess | Speaker::Boss(Place::Throne) => 5,
            Speaker::Boss(_) => 4,
            Speaker::Seogi => 6,
            Speaker::Gatekeeper => 7,
            // 돌을 가는 듯한 낮은 목소리. 그렝이는 싸울 때도 같다.
            Speaker::Greng => 4,
            // 등에서 나던 목소리의 주인이다.
            Speaker::Lamp | Speaker::Byeotnwi => 5,
            Speaker::Peddler(Place::Clock) => 7,
            Speaker::Peddler(Place::Crystal) => 8,
            Speaker::Peddler(Place::Heart) => 9,
            Speaker::Peddler(Place::Throne) => 10,
            Speaker::Peddler(_) => 6,
        }));
    }
    // 너새의 말이 끊긴 사이에 바람이 불고, 줄이 끊기고, 두 사람의 무릎이 바닥에 닿는다.
    heard.extend(match world.talk.as_ref().and_then(|t| t.hush()) {
        Some(1) => Some(Effect::Cast(sim::spell::Spell::Gust)),
        Some(SNAP) => Some(Effect::Snap),
        Some(t) if t == SNAP + 14 => Some(Effect::Land(1)),
        _ => None,
    });
    heard.extend(keep::cellar::heard(world));
    // 떠나는 너새의 날갯짓. 천천히 차고 올라 빨라진다.
    if world.talk.as_ref().and_then(|t| t.leaving()).is_some_and(|t| matches!(t, 1 | 45 | 75 | 100)) {
        heard.push(Effect::Cast(sim::spell::Spell::Gust));
    }
    if (now.menu, now.sheet, now.bag) != (before.menu, before.sheet, before.bag) {
        heard.push(Effect::Select);
    }
    // 문은 규칙을 멈춘 연출에서도 열린다.
    if now.gates > before.gates {
        heard.push(Effect::Gate);
    }
    let near = |at: Vec3| world.players.iter().flatten().any(|p| p.pos.distance(at) < 25.0);
    if before.stops(world).any(|at| world.paused() || near(at)) {
        heard.push(Effect::Thud);
    }
    if let Some(n) = before.fell(world).filter(|n| *n > 0) {
        // 그렝이는 터지지 않고 돌짐이 쏟아진다. 턱을 들이받는 소리(48 + 4)다.
        let fall = if world.place() == Place::Keep { Effect::Cue(works::lane(Place::Keep), 52) } else { Effect::Blast };
        heard.extend(fx::CHAIN.contains(&n).then_some(fall));
        heard.extend((n == fx::CHAIN[3] + 8).then_some(Effect::Fanfare));
    }
    // 멈춘 동안에는 지난 틱의 일이 그대로 남아 있으므로 다시 듣지 않는다.
    if now.tick == before.tick {
        return heard;
    }
    // 앞서 주운 동전의 소리에 이어 높아진다.
    let chain = world.notices.iter().filter(|n| n.event == Event::Coin && n.tick < now.tick && now.tick - n.tick < 40).count().min(4);
    heard.extend(world.notices.iter().filter(|n| n.tick + n.event.late() == now.tick).map(|n| match n.event {
        Event::Pop(_) => Effect::Pop,
        Event::Spent { who, .. } => Effect::Spent(who),
        Event::Crash(size) if size >= SLAM => Effect::Quake,
        // 심장의 둘째 모습부터는 돌이 아니라 물이 떨어진다.
        Event::Crash(_) if world.place() == Place::Heart && world.level.floor.as_ref().and_then(|f| f.boss.as_ref()).is_some_and(|b| b.form() > 1) => Effect::Pop,
        Event::Crash(size) if size > 1.0 => Effect::Blast,
        Event::Crash(_) => Effect::Boot,
        Event::Damage(_) => Effect::Hit,
        Event::Weak(_) => Effect::Weak,
        Event::Guarded => Effect::Clang,
        // 막이 깨지는 소리가 아니라 팽팽하던 줄이 튀는 소리다.
        Event::Snapped => Effect::Unhook,
        Event::Broken => Effect::Sunder,
        // 팡파르는 다 터진 뒤에 울린다.
        Event::Downed | Event::Fanfare => Effect::Blast,
        Event::Learned(_) if world.falling().is_some() => Effect::Blast,
        Event::Hurt(_) => Effect::Hurt,
        Event::Heal(_) => Effect::Heal,
        Event::LevelUp => Effect::LevelUp,
        Event::Key => Effect::Key,
        Event::Coin => Effect::Coin(chain),
        Event::Pick => Effect::Coin(0),
        Event::Bought => Effect::Buy,
        Event::Saved => Effect::Save,
        Event::Locked(_) => Effect::Locked,
        Event::Slip => Effect::Slip,
        Event::Sleep => Effect::Lull,
        Event::Kick | Event::Heave => Effect::Boot,
        Event::Bounce(count) => Effect::Bounce(count.min(2) as usize),
        Event::Faint => Effect::Faint,
        Event::Secret => Effect::Key,
        Event::Learned(_) => Effect::Fanfare,
        Event::Whistle => Effect::Whistle,
        Event::Knock(hits) => Effect::Knock((hits as usize - 1).min(8)),
        Event::Prize(Prize::Coins(_), _) => Effect::Buy,
        Event::Prize(..) => Effect::Save,
        Event::Cast(spell) => Effect::Cast(spell),
        Event::Fizzle => Effect::Fizzle,
        Event::Blast => Effect::Blast,
        Event::Shatter { .. } => Effect::Shatter,
        Event::Unseal { element, .. } => Effect::Unseal(element),
        Event::Struck => Effect::Switch,
        Event::Thud(_) => Effect::Thud,
        Event::Uncork => Effect::Cast(sim::spell::Spell::Whirl),
        Event::Cue(n) => Effect::Cue(works::lane(world.place()), n as usize),
    }));
    let balls = || world.level.enemies.iter().filter(|e| near(e.pos)).filter_map(|e| e.ball.as_ref());
    let changes = [
        (now.tick.is_multiple_of(9) && balls().any(|b| b.roll.is_some()), Effect::Rumble),
        (now.tick.is_multiple_of(8) && world.players.iter().flatten().any(|p| p.jet.is_some()), Effect::Spray),
        (balls().any(|b| b.left < BALL_WARNING && b.left % 30 == 29), Effect::Wobble),
        (now.fighting && !before.fighting, Effect::BossAppear),
        (before.slain(world).is_some(), Effect::Slain),
        // 맞힌 것은 위에서 이미 울렸다.
        (now.switches > before.switches && !heard.contains(&Effect::Switch), Effect::Switch),
    ];
    heard.extend(changes.into_iter().filter(|c| c.0).map(|c| c.1));
    for (i, (old, new)) in before.players.iter().zip(&now.players).enumerate() {
        let (Some(old), Some(new)) = (old, new) else { continue };
        let down = |p: &Player| p.state != State::Active;
        let changed = |p: &Player| p.rolling || p.dash > 0 || p.gliding;
        let doubled = new.flip > old.flip;
        let landed = new.ground.is_some() && old.ground.is_none();
        let kicked = new.kick > old.kick;
        let changes = [
            (doubled, Effect::DoubleJump),
            (kicked, Effect::Kick),
            // 구른 발이 땅에 닿는 소리
            (new.ground.is_some() && new.stomp != old.stomp && new.stomp == STOMP_TICKS - STOMP_HIT, Effect::Land(1)),
            (!doubled && !kicked && new.vel.y > 4.0 && new.vel.y - old.vel.y > 4.0, Effect::Jump),
            (landed && old.pounding, Effect::Slam),
            (landed && !old.pounding && old.vel.y < -6.0, Effect::Land(if old.vel.y < -19.0 { 2 } else { usize::from(old.vel.y < -11.0) })),
            (new.dash > old.dash, Effect::Dash),
            (new.cooldown > old.cooldown, Effect::Shoot(i, world.heroes[i].weapon)),
            (new.hook.is_some() && old.hook.is_none(), Effect::Hook),
            (punch::unhooked(old, new), Effect::Unhook),
            (changed(new) && !changed(old) && new.dash == 0, Effect::Transform),
            (down(new) && !down(old), Effect::Faint),
        ];
        heard.extend(changes.into_iter().filter(|c| c.0).map(|c| c.1));
    }
    heard
}

/// 1층에서 시작한다. `--course`를 붙이면 앞서 만든 시험 코스를, `--place=Clock`처럼 붙이면 그 층을, `--place=Shop --keep=Garden`처럼 붙이면 그 층의 가게를, `--rooms`를 붙이면 정원의 새 방만 따로 연다.
fn level() -> Level {
    let rooms = std::env::args().any(|a| a == "--rooms");
    let place = if rooms { Place::Rooms } else { asked("--place=").unwrap_or(Place::Roof) };
    if std::env::args().any(|a| a == "--course") { Level::greybox() } else if place == Place::Shop { Level::shop(asked("--keep=").unwrap_or(Place::Hub)) } else { Level::of(place) }
}

fn asked(option: &str) -> Option<Place> {
    let name = std::env::args().find_map(|a| a.strip_prefix(option).map(str::to_owned))?;
    PLACES.into_iter().chain([Place::Rooms, Place::Shop, Place::Roof, Place::Well, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple, Place::Summit]).find(|p| format!("{p:?}") == name)
}

fn main() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        before(info);
        report(info);
    }));
    // 확인용. `--critters=Garden,Run --shot=0`: 기본 적을 가까이서 찍고 끝낸다. 적는 법은 `critters/sheet.rs`에 있다.
    if let Some(what) = std::env::args().find_map(|a| a.strip_prefix("--critters=").map(str::to_owned)) {
        let ticks = std::env::args().find_map(|a| a.strip_prefix("--shot=").map(str::to_owned));
        let ticks = ticks.unwrap_or("0".to_owned());
        // `--critters=Folk`나 `--critters=Seogi`는 정령 대신 식구들이다.
        if !folk::sheet::shoot(&what, &ticks) {
            critters::sheet::shoot(&what, &ticks);
        }
        return;
    }
    // `--demo`: 두 캐릭터가 자동으로 코스를 달린다.
    let demo = std::env::args().any(|a| a == "--demo");
    let pads = Gilrs::new().inspect_err(|e| eprintln!("패드를 사용할 수 없습니다: {e}")).ok();
    // 앱 번호는 Steam이 알려 준다. 개발할 때는 실행하는 폴더의 `steam_appid.txt`에서 읽는다.
    #[cfg(feature = "steam")]
    let steam = steamworks::Client::init().inspect_err(|e| eprintln!("Steam 없이 시작합니다: {e}")).ok();
    let mut world = World::new(level());
    // 시험 방에는 이야기가 없다.
    world.story = world.place() != Place::Rooms;
    if matches!(world.place(), Place::Heart | Place::Throne) {
        // 이 두 층은 바람, 불, 물을 모두 얻은 뒤에만 들어올 수 있다.
        [sim::rpg::GUST, sim::rpg::FLAME, sim::rpg::TIDE].into_iter().for_each(|w| world.party.own(w));
    }
    // 확인용. `--place=Well --won=Belfry`: 그 층을 막 이기고 우물 마당으로 돌아온다. 앞의 층도 이긴 것으로 친다.
    if let Some(n) = asked("--won=").and_then(|p| sim::well::LEAVES.iter().position(|q| *q == p)) {
        sim::well::win(&mut world, n);
    }
    // 확인용. `--wand=6`: 모든 무기를 가지고 그 번호를 든 채로 시작한다.
    let wand = std::env::args().find_map(|a| a.strip_prefix("--wand=")?.parse().ok()).filter(|w| *w < sim::rpg::WEAPONS.len());
    if let Some(wand) = wand {
        (0..sim::rpg::WEAPONS.len()).for_each(|w| world.party.own(w));
        world.heroes.iter_mut().for_each(|h| h.weapon = wand);
    }
    // 확인용. `--boss`나 `--boss=2`: `--place`의 보스 방에서, 적은 단계(1~10)부터 시작한다.
    let boss = std::env::args().find_map(|a| if a == "--boss" { Some(1) } else { a.strip_prefix("--boss=")?.parse::<usize>().ok() });
    if let Some(phase) = boss {
        world.face_boss(phase.saturating_sub(1));
    }
    // 확인용. `--room=3`: `--place`의 그 방에서 시작한다. 방은 서쪽부터 0번이다.
    let room = std::env::args().find_map(|a| a.strip_prefix("--room=").map(|n| n.parse().expect("--room에는 방 번호를 적어 주세요")));
    if let Some(room) = room
        && !world.start_in(room)
    {
        eprintln!("{room}번 방에는 이정표가 없어 층의 처음부터 시작합니다");
    }
    if world.place() == Place::Summit {
        // 다섯 잎을 얻고 돌을 놓은 다음의 일이다.
        sim::summit::climb(&mut world);
        if room == Some(sim::summit::DOWN) {
            sim::summit::set(&mut world);
        }
    }
    let slot = if wand.is_some() || boss.is_some() || room.is_some() || demo || asked("--place=").is_some() || world.place() == Place::Rooms || world.level.floor.is_none() { None } else { save::Slot::open(&mut world) };
    // 확인용. `--menu=1`: 시작 화면의 설정, `--menu=2`: 그래픽을, `--menu=3`: 컨트롤러 화면을 연 채로 시작한다.
    let page = match std::env::args().find_map(|a| a.strip_prefix("--menu=").map(str::to_owned)).as_deref() {
        Some("1") => Page::Common,
        Some("2") => Page::Graphics,
        _ => Page::Main,
    };
    let casts = [(shapes::ONE, shapes::CAT), (shapes::TWO, shapes::BIRD)].map(|(kid, beast)| Cast::new([kid, beast].map(Skeleton::load)));
    let settings = Settings::load();
    lang::set(settings.lang);
    let mut app = App {
        animators: std::array::from_fn(|i| Animator::new(&casts[i])),
        troupe: Troupe::load(),
        puppet: Puppet::default(),
        critters: Critters::load(),
        folk: Default::default(),
        lanterns: Default::default(),
        duos: Default::default(),
        links: links::Links::default(),
        casts,
        // `--wand`로 시작하면 갈아입는 모습부터 보여 준다.
        forms: if wand.is_some() { Default::default() } else { std::array::from_fn(|i| Form::wearing(world.worn(i))) },
        front: title::scenery(),
        menu: Menu::new(page),
        console: None,
        flight: None,
        leaning: [0; 2],
        window: None,
        renderer: None,
        pads,
        #[cfg(feature = "steam")]
        steam,
        keys: HashSet::new(),
        mouse: Vec2::ZERO,
        clicks: HashSet::new(),
        quick: Default::default(),
        grabbed: false,
        devices: [None, None],
        place: world.place(),
        room: world.room(),
        camps: vec![],
        passed: 0,
        script: None,
        scenery: vec![],
        mood: hall::Mood::OPEN,
        lamps: vec![],
        world,
        demo,
        held: vec![],
        slot,
        settings,
        sound: None,
        quit: false,
        started: Instant::now(),
        rebuilt: Instant::now(),
        saved: Instant::now(),
        last: Instant::now(),
        pending: 0.0,
        stats: Stats::new(),
        split: Split { open: 0.0, stacked: false },
        posed: Pose::new(Vec3::ZERO, Vec3::NEG_Z),
        stage: 0.0,
        bars: 0.0,
        away: 1.0,
        punch: Default::default(),
        idle: 0,
    };
    app.furnish();
    if std::env::args().any(|a| a == "--menu=3") {
        app.console = Some(Console::default());
    }
    if demo {
        // 확인용. `--alone=2`: 2P 혼자 달린다.
        let alone = std::env::args().find_map(|a| a.strip_prefix("--alone=")?.parse::<usize>().ok());
        (0..2).filter(|i| alone.is_none_or(|n| n == i + 1)).for_each(|i| app.world.join(i));
        // 화면에 키보드 버튼을 보여 준다. 입력은 자동이라 쓰이지 않는다.
        app.devices = [Some(Device::Keyboard(0)), Some(Device::Keyboard(1))];
    }
    // 확인용. `--at=x,y,z`: 발을 그 자리에 두고 가만히 선다. `--press=s60,a90`: 그 틱에 특수 동작(s), 공격(a), 점프(j), 대시(d), 원소 스킬(q), 짝의 스킬(w), 메뉴(m), 능력치 창(i), 무기 바꾸기(b)를 누르고 1~4로 원소를 고른다.
    if let Some(at) = std::env::args().find_map(|a| a.strip_prefix("--at=").map(str::to_owned)) {
        let at: Vec<f32> = at.split(',').map(|v| v.parse().expect("--at에는 x,y,z를 적어 주세요")).collect();
        app.world.stand(Vec3::from_slice(&at));
        app.world.drain = false;
        app.world.story = false;
        let press = std::env::args().find_map(|a| a.strip_prefix("--press=").map(str::to_owned)).unwrap_or_default();
        let key = |p: &str| Some((p.chars().next()?, p.get(1..)?.parse().ok()?));
        app.script = Some(press.split(',').filter_map(key).collect());
    }
    // 확인용. `--folk=Seogi,Talk,2,0,-3,90`: 식구 한 사람을 그 자세로 발자리에 세우고 왼쪽으로 돌린다(도). 여러 번 적을 수 있다.
    for a in std::env::args().filter_map(|a| a.strip_prefix("--folk=").map(str::to_owned)) {
        use sim::folk::{Pose, Stand, Who};
        let parts: Vec<&str> = a.split(',').collect();
        let who = [Who::Seogi, Who::Jangyeo, Who::Dangmok, Who::Byeotnwi].into_iter().find(|w| format!("{w:?}") == parts[0]).expect("--folk에 모르는 사람이 있습니다");
        let pose = [Pose::Rest, Pose::Look, Pose::Talk, Pose::Walk, Pose::Write, Pose::Offer, Pose::Bow, Pose::Kneel].into_iter().find(|p| format!("{p:?}") == parts[1]).expect("--folk에 모르는 자세가 있습니다");
        let at: Vec<f32> = parts[2..].iter().map(|v| v.parse().expect("--folk에는 누구,자세,x,y,z,각도를 적어 주세요")).collect();
        app.world.folk.push(Stand { who, feet: Vec3::from_slice(&at), facing: Quat::from_rotation_y(at[3].to_radians()) * Vec3::NEG_Z, pose, since: app.world.tick });
    }
    // `--demo --shot=300,900`: 창 없이 그 틱의 화면을 shot-300.png처럼 저장하고 끝낸다. `300-340`은 그 사이의 모든 틱이다.
    if let Some(ticks) = std::env::args().find_map(|a| a.strip_prefix("--shot=").map(str::to_owned)) {
        app.shoot(&ticks);
        return;
    }
    // `--demo --place=Garden --room=1 --film=20`: 그 방을 지나는 동안의 화면을 film.png 한 장에 모으고 끝낸다.
    if let Some(count) = std::env::args().find_map(|a| a.strip_prefix("--film=").map(str::to_owned)) {
        app.film(count.parse().expect("--film에는 장 수를 적어 주세요"));
        return;
    }
    app.sound = Sound::new();
    let event_loop = EventLoop::new().expect("창 시스템에 연결할 수 없습니다");
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut app).expect("이벤트 루프 오류");
    app.save();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numpad_alone_plays_every_second_player_action() {
        use KeyCode::*;
        let pad = [Numpad8, Numpad5, Numpad4, Numpad6, Numpad0, NumpadAdd, Numpad1, Numpad2, Numpad3, Numpad7, NumpadSubtract, Numpad9, NumpadMultiply, NumpadDivide];
        assert_eq!(pad.map(numpad), KEYS[1]);
        assert_eq!((numpad(NumpadEnter), numpad(NumpadDecimal)), (Enter, SHEETS[1]));
        let all = [KEYS.concat(), PICKS.concat(), SHEETS.to_vec()].concat();
        for (n, &key) in all.iter().enumerate() {
            assert_eq!(numpad(key), key);
            assert!(!all[..n].contains(&key) && key != CENTER, "{key:?}를 두 번 쓴다");
        }
    }
}
