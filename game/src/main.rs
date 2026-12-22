mod anim;
mod models;
mod render;
mod shapes;

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anim::{Animator, Cast, Skeleton};
use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};
use glam::Vec2;
use render::{Frame, Instance, Renderer};
use sim::level::Level;
use sim::{DT, Input, World};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

/// 앞, 뒤, 왼쪽, 오른쪽, 점프, 구르기, 공격, 특수 동작, 대시
type Keys = [KeyCode; 9];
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
    ],
];

#[derive(Clone, Copy, PartialEq)]
enum Device {
    Keyboard(usize),
    Pad(GamepadId),
}

struct App {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    pads: Option<Gilrs>,
    keys: HashSet<KeyCode>,
    devices: [Option<Device>; 2],
    world: World,
    /// 움직이지 않는 배경.
    scenery: Vec<Instance>,
    casts: [Cast; 2],
    animators: [Animator; 2],
    demo: bool,
    last: Instant,
    pending: f32,
    stats: Stats,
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
    fn restart(&mut self) {
        let joined = self.world.players.each_ref().map(Option::is_some);
        self.world = World::new(level());
        self.animators = std::array::from_fn(|i| Animator::new(&self.casts[i]));
        for i in (0..2).filter(|&i| joined[i]) {
            self.world.join(i);
        }
    }

    /// 아직 배정되지 않은 장치에서 점프나 시작을 누르면 빈자리에 들어온다.
    fn join(&mut self, device: Device) {
        if self.demo || self.devices.contains(&Some(device)) {
            return;
        }
        if let Some(i) = self.devices.iter().position(Option::is_none) {
            self.devices[i] = Some(device);
            // 1P 패드가 끊겼다 다시 연결된 경우 캐릭터는 그대로 있다.
            if self.world.players[i].is_none() {
                self.world.join(i);
            }
        }
    }

    fn poll_pads(&mut self) {
        while let Some(event) = self.pads.as_mut().and_then(Gilrs::next_event) {
            let device = Device::Pad(event.id);
            match event.event {
                EventType::ButtonPressed(Button::Start, _) if self.world.finished.is_some() => self.restart(),
                EventType::ButtonPressed(Button::South | Button::Start, _) => self.join(device),
                EventType::ButtonPressed(Button::Select, _) if self.devices[1] == Some(device) => {
                    self.devices[1] = None;
                    self.world.leave(1);
                }
                EventType::Disconnected => {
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

    fn input(&self, i: usize) -> Input {
        if self.demo {
            return self.world.bot(i);
        }
        match self.devices[i] {
            Some(Device::Keyboard(set)) => {
                let [up, down, left, right, jump, roll, attack, special, dash] = KEYS[set].map(|k| self.keys.contains(&k));
                let axis = |plus, minus| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
                Input { stick: Vec2::new(axis(right, left), axis(up, down)), jump, roll, attack, special, dash }
            }
            Some(Device::Pad(id)) => {
                let Some(pad) = self.pads.as_ref().and_then(|g| g.connected_gamepad(id)) else {
                    return Input::default();
                };
                Input {
                    stick: Vec2::new(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY)),
                    jump: pad.is_pressed(Button::South),
                    roll: pad.is_pressed(Button::RightTrigger2),
                    attack: pad.is_pressed(Button::West),
                    special: pad.is_pressed(Button::East),
                    dash: pad.is_pressed(Button::RightTrigger),
                }
            }
            None => Input::default(),
        }
    }

    fn frame(&mut self) {
        self.poll_pads();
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
        let frame = self.scene(t);
        if let Some(renderer) = &mut self.renderer
            && !renderer.draw(&frame)
        {
            // 가려진 창에서 CPU를 낭비하지 않는다.
            std::thread::sleep(Duration::from_millis(10));
        }
        self.stats.frames += 1;
        self.update_title();
    }

    /// 규칙을 한 틱 진행하고 동작을 맞춘다.
    fn tick(&mut self) {
        self.world.step([self.input(0), self.input(1)]);
        let won = self.world.finished.is_some();
        for (i, animator) in self.animators.iter_mut().enumerate() {
            if let Some(p) = &self.world.players[i] {
                // 상자는 1P만 든다.
                let carrying = i == 0 && self.world.level.crates.iter().any(|c| c.held);
                animator.tick(&self.casts[i], p, carrying, won);
            }
        }
    }

    /// 그릴 것을 모은다. `t`는 두 틱 사이의 위치다.
    fn scene(&self, t: f32) -> Frame {
        // 혼자면 전체 화면, 둘이면 1P가 왼쪽 화면을 쓴다.
        let mut views: Vec<_> = (0..2)
            .filter(|&i| self.world.players[i].is_some())
            .map(|i| self.world.prev_cameras[i].lerp(&self.world.cameras[i], t))
            .map(|camera| (camera.eye(), camera.target()))
            .collect();
        if views.is_empty() {
            views.push((self.world.cameras[0].eye(), self.world.cameras[0].target()));
        }
        let time = (self.world.tick as f32 + t) * DT;
        let mut instances = self.scenery.clone();
        let (actors, bones) = models::actors(&self.world, t, self.devices, &self.casts, &self.animators);
        instances.extend(actors);
        // 반투명한 것은 순서를 지켜 맨 뒤에, 나머지는 도형끼리 모아서 그린다.
        instances.sort_by_key(|i| if i.color.w < 1.0 { (1, 0) } else { (0, i.shape) });
        Frame { views, instances, bones, time }
    }

    fn shoot(&mut self, ticks: &str) {
        let renderer = Renderer::new(None, 1280, 720);
        for tick in ticks.split(',').map(|t| t.parse().expect("--shot에는 틱 번호를 적어 주세요")) {
            while self.world.tick < tick {
                self.tick();
            }
            let frame = self.scene(1.0);
            let path = format!("shot-{tick}.png");
            let start = Instant::now();
            let picture = renderer.capture(&frame);
            let took = start.elapsed().as_secs_f32() * 1000.0;
            picture.save(&path).expect("그림을 저장할 수 없습니다");
            println!("{path}: 도형 {}개, 읽어 오기까지 {took:.1}ms", frame.instances.len());
        }
    }

    fn update_title(&mut self) {
        let elapsed = self.stats.since.elapsed().as_secs_f32();
        if elapsed < 0.5 {
            return;
        }
        let mut title = match self.world.finished {
            Some(tick) => format!("완주 {:.1}초! R 또는 Start로 다시", tick as f32 * DT),
            None if self.world.players[0].is_none() => "점프를 눌러 시작 (Space / Enter / 패드 A)".into(),
            None => format!("{:.1}초", self.world.tick as f32 * DT),
        };
        for (i, p) in self.world.players.iter().enumerate() {
            if let Some(p) = p {
                title += &format!(" | {}P {:.1} m/s", i + 1, p.speed());
            }
        }
        if let Some(garden) = &self.world.level.garden {
            title += &format!(" | 동전 {}{}", garden.purse, if garden.key.is_none() { " | 열쇠" } else { "" });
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
        let attributes = Window::default_attributes().with_inner_size(LogicalSize::new(1280, 720));
        let window = Arc::new(event_loop.create_window(attributes).expect("창을 만들 수 없습니다"));
        let size = window.inner_size();
        self.renderer = Some(Renderer::new(Some(window.clone()), size.width, size.height));
        self.window = Some(window);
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
            WindowEvent::Focused(false) => self.keys.clear(),
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(key) = event.physical_key else { return };
                if event.state == ElementState::Released {
                    self.keys.remove(&key);
                    return;
                }
                if event.repeat {
                    return;
                }
                self.keys.insert(key);
                match key {
                    KeyCode::Escape => event_loop.exit(),
                    KeyCode::KeyR => self.restart(),
                    _ => {
                        if let Some(set) = KEYS.iter().position(|keys| keys[4] == key) {
                            self.join(Device::Keyboard(set));
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => self.frame(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

/// 성 1층에서 시작한다. `--course`를 붙이면 앞서 만든 시험 코스를 연다.
fn level() -> Level {
    if std::env::args().any(|a| a == "--course") { Level::greybox() } else { Level::garden() }
}

fn main() {
    // `--demo`: 두 캐릭터가 자동으로 코스를 달린다.
    let demo = std::env::args().any(|a| a == "--demo");
    let pads = Gilrs::new().inspect_err(|e| eprintln!("패드를 사용할 수 없습니다: {e}")).ok();
    let world = World::new(level());
    let casts = [(shapes::ONE, shapes::CAT), (shapes::TWO, shapes::BIRD)].map(|(kid, beast)| Cast { kid: Skeleton::load(kid), beast: Skeleton::load(beast) });
    let mut app = App {
        animators: std::array::from_fn(|i| Animator::new(&casts[i])),
        casts,
        window: None,
        renderer: None,
        pads,
        keys: HashSet::new(),
        devices: [None, None],
        scenery: models::scenery(&world.level),
        world,
        demo,
        last: Instant::now(),
        pending: 0.0,
        stats: Stats::new(),
    };
    if demo {
        app.world.join(0);
        app.world.join(1);
        // 안내판에 키보드 버튼을 보여 준다. 입력은 자동이라 쓰이지 않는다.
        app.devices = [Some(Device::Keyboard(0)), Some(Device::Keyboard(1))];
    }
    // `--demo --shot=300,900`: 창 없이 그 틱의 화면을 shot-300.png처럼 저장하고 끝낸다.
    if let Some(ticks) = std::env::args().find_map(|a| a.strip_prefix("--shot=").map(str::to_owned)) {
        app.shoot(&ticks);
        return;
    }
    let event_loop = EventLoop::new().expect("창 시스템에 연결할 수 없습니다");
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut app).expect("이벤트 루프 오류");
}
