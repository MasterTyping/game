mod render;

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use render::{Cube, Renderer};
use sim::level::{EnemyKind, Lesson, Level, Look, SwitchKind};
use sim::{DT, Input, Player, RADIUS, World};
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
        self.world = World::new(Level::greybox());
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
            self.world.step([self.input(0), self.input(1)]);
            self.stats.ticks += 1;
        }
        self.stats.sim += now.elapsed();

        let t = self.pending / DT;
        // 혼자면 전체 화면, 둘이면 1P가 왼쪽 화면을 쓴다.
        let mut views: Vec<_> = (0..2)
            .filter(|&i| self.world.players[i].is_some())
            .map(|i| self.world.prev_cameras[i].lerp(&self.world.cameras[i], t))
            .map(|camera| (camera.eye(), camera.target()))
            .collect();
        if views.is_empty() {
            views.push((self.world.cameras[0].eye(), self.world.cameras[0].target()));
        }
        let cubes = scene(&self.world, t, self.devices);
        if let Some(renderer) = &mut self.renderer
            && !renderer.draw(&views, &cubes)
        {
            // 가려진 창에서 CPU를 낭비하지 않는다.
            std::thread::sleep(Duration::from_millis(10));
        }
        self.stats.frames += 1;
        self.update_title();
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
        self.renderer = Some(Renderer::new(window.clone()));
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

fn cube(center: Vec3, rot: Quat, size: Vec3, color: Vec4, grid: f32) -> Cube {
    Cube { model: Mat4::from_scale_rotation_translation(size, rot, center), color, grid, pad: [0.0; 3] }
}

/// 스위치와 그것이 움직이는 문은 같은 색이다.
fn group_color(group: usize) -> Vec3 {
    [
        Vec3::new(0.9, 0.15, 0.2),
        Vec3::new(0.15, 0.75, 0.3),
        Vec3::new(0.65, 0.25, 0.9),
        Vec3::new(0.1, 0.7, 0.85),
        Vec3::new(0.95, 0.65, 0.05),
        Vec3::new(0.95, 0.35, 0.65),
        Vec3::new(0.35, 0.45, 0.95),
        Vec3::new(0.35, 0.3, 0.3),
        Vec3::new(0.6, 0.85, 0.2),
        Vec3::new(0.95, 0.5, 0.35),
        Vec3::new(0.2, 0.6, 0.55),
    ][group % 11]
}

/// 순서 퍼즐의 기호. 색을 구별하기 어려워도 모양으로 알 수 있다.
fn symbol(order: usize) -> (Vec3, Vec3) {
    [
        (Vec3::new(0.95, 0.2, 0.15), Vec3::splat(1.1)),
        (Vec3::new(1.0, 0.85, 0.1), Vec3::new(0.5, 1.9, 0.5)),
        (Vec3::new(0.15, 0.45, 1.0), Vec3::new(1.9, 0.5, 0.5)),
    ][order % 3]
}

/// 안내판에 적을 동작과 버튼.
fn lesson_text(lesson: Lesson, device: Option<Device>) -> [&'static str; 2] {
    // 점프, 특수 동작, 대시 버튼
    let [jump, special, dash] = match device {
        Some(Device::Keyboard(0)) => ["SPACE", "G", "E"],
        Some(Device::Keyboard(_)) => ["ENTER", "SLASH", "COMMA"],
        Some(Device::Pad(_)) => ["A", "B", "RB"],
        None => ["", "", ""],
    };
    match lesson {
        Lesson::Dash => ["JUMP DASH", dash],
        Lesson::Hook => ["HOOK", special],
        Lesson::Launch => ["JUMP", jump],
        Lesson::Throw => ["THROW", special],
        Lesson::Glide => ["GLIDE", special],
    }
}

/// A부터 Z까지, 가로 3칸 세로 5칸. 8진수 한 자리가 위에서부터 한 줄이다.
const FONT: [u16; 26] = [
    0o25755, 0o65656, 0o34443, 0o65556, 0o74647, 0o74644, 0o34553, 0o55755, 0o72227, 0o11152, 0o55655, 0o44447,
    0o57755, 0o65555, 0o75557, 0o65644, 0o25563, 0o65655, 0o34216, 0o72222, 0o55557, 0o55552, 0o55775, 0o55255,
    0o55222, 0o71247,
];

fn draw_text(cubes: &mut Vec<Cube>, text: &str, center: Vec3, across: Vec3, color: Vec3) {
    const DOT: f32 = 0.24;
    let rot = Quat::from_rotation_arc(Vec3::X, across);
    let left = -(text.len() as f32 * 4.0 - 2.0) / 2.0;
    for (i, c) in text.bytes().enumerate().filter(|(_, c)| c.is_ascii_uppercase()) {
        let glyph = FONT[usize::from(c - b'A')];
        for bit in (0..15).filter(|bit| glyph >> (14 - bit) & 1 == 1) {
            let (row, column) = (bit / 3, bit % 3);
            let offset = Vec3::new(left + (i * 4 + column) as f32, 2.0 - row as f32, 0.0) * DOT;
            cubes.push(cube(center + rot * offset, rot, Vec3::splat(DOT), color.extend(1.0), 0.0));
        }
    }
}

fn scene(world: &World, t: f32, devices: [Option<Device>; 2]) -> Vec<Cube> {
    let barrier = |b: &&sim::level::Block| b.look == Look::Barrier;
    let mut cubes: Vec<Cube> = world
        .level
        .blocks
        .iter()
        .filter(|b| !barrier(b))
        .map(|b| {
            let color = match b.look {
                Look::Floor => Vec4::new(0.62, 0.62, 0.64, 1.0),
                Look::Slope => Vec4::new(0.48, 0.60, 0.52, 1.0),
                Look::Prop => Vec4::new(0.72, 0.55, 0.38, 1.0),
                Look::Goal => Vec4::new(0.95, 0.80, 0.15, 1.0),
                Look::Barrier => unreachable!("막은 마지막에 따로 그린다"),
                Look::Gate(group) => group_color(group).extend(1.0),
            };
            cube(b.center, b.rot, b.half * 2.0, color, 1.0)
        })
        .collect();
    // 카메라를 감싸는 큰 상자가 안개색으로 칠해져 하늘이 된다.
    cubes.push(cube(Vec3::ZERO, Quat::IDENTITY, Vec3::splat(4000.0), Vec4::ONE, 0.0));
    for sign in &world.level.signs {
        // 혼자면 비어 있는 자리의 안내는 필요 없다.
        if world.players[sign.player].is_none() {
            continue;
        }
        let [action, button] = lesson_text(sign.lesson, devices[sign.player]);
        draw_text(&mut cubes, action, sign.pos + Vec3::Y * 0.8, sign.across, Vec3::new(0.1, 0.12, 0.2));
        draw_text(&mut cubes, button, sign.pos - Vec3::Y * 0.8, sign.across, Vec3::new(0.95, 0.3, 0.05));
    }
    draw_devices(&mut cubes, world);
    draw_puzzles(&mut cubes, world, t);
    draw_enemies(&mut cubes, world, t);
    for shot in &world.shots {
        let color = if shot.owner == 0 { Vec4::new(1.0, 0.8, 0.2, 1.0) } else { Vec4::new(0.3, 0.9, 1.0, 1.0) };
        cubes.push(cube(shot.prev_pos.lerp(shot.pos, t), Quat::IDENTITY, Vec3::splat(0.4), color, 0.0));
    }
    let players = || world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?)));
    for (i, p) in players() {
        draw_player(&mut cubes, world, i, p, p.prev_pos.lerp(p.pos, t));
    }
    // 반투명한 버블은 다른 것을 모두 그린 뒤에 그린다.
    for (_, p) in players().filter(|(_, p)| !p.active()) {
        let color = Vec4::new(0.7, 0.95, 1.0, 0.35);
        cubes.push(cube(p.prev_pos.lerp(p.pos, t), Quat::IDENTITY, Vec3::splat(1.8), color, 0.0));
    }
    for b in world.level.blocks.iter().filter(barrier) {
        cubes.push(cube(b.center, b.rot, b.half * 2.0, Vec4::new(0.6, 0.8, 1.0, 0.18), 0.0));
    }
    cubes
}

fn draw_devices(cubes: &mut Vec<Cube>, world: &World) {
    for s in &world.level.switches {
        // 켜지면 하얗게 빛난다.
        let color = group_color(s.group).lerp(Vec3::ONE, if s.on_until >= world.tick { 0.8 } else { 0.0 });
        for at in sim::spots(s, world.solo()) {
            if let Some(order) = s.order {
                let (color, size) = symbol(order);
                let color = if s.on_until > 0 { Vec3::ONE } else { color };
                cubes.push(cube(at, heading(world, at), size, color.extend(1.0), 0.0));
                continue;
            }
            match s.kind {
                SwitchKind::Target => {
                    let spin = Quat::from_rotation_y(world.tick as f32 * 0.04) * Quat::from_rotation_x(0.8);
                    cubes.push(cube(at, spin, Vec3::splat(1.2), color.extend(1.0), 0.0));
                }
                SwitchKind::Plate => {
                    cubes.push(cube(at, Quat::IDENTITY, Vec3::new(2.6, 0.2, 2.6), color.extend(1.0), 0.0));
                }
            }
        }
    }
}

/// 코스 방향으로 놓인 물체의 회전.
fn heading(world: &World, at: Vec3) -> Quat {
    let dir = world.level.dir(world.level.progress(at));
    Quat::from_rotation_y((-dir.x).atan2(-dir.z))
}

fn draw_puzzles(cubes: &mut Vec<Cube>, world: &World, t: f32) {
    for board in &world.level.boards {
        let rot = Quat::from_rotation_arc(Vec3::X, board.across);
        let back = rot * Vec3::NEG_Z * 0.5;
        cubes.push(cube(board.pos + back, rot, Vec3::new(7.4, 2.8, 0.2), Vec4::new(0.12, 0.12, 0.16, 1.0), 0.0));
        // 왼쪽부터 쏠 순서다. 맞힌 것은 하얗게 바뀐다.
        for order in 0..3 {
            let (color, size) = symbol(order);
            let color = if order < world.sequence_done(board.group) { Vec3::ONE } else { color };
            let at = board.pos + board.across * (order as f32 - 1.0) * 2.4;
            cubes.push(cube(at, rot, size, color.extend(1.0), 0.0));
        }
    }
    for c in &world.level.crates {
        let pos = c.prev_pos.lerp(c.pos, t);
        let rot = heading(world, pos);
        cubes.push(cube(pos, rot, Vec3::splat(1.2), group_color(c.group).extend(1.0), 0.0));
        cubes.push(cube(pos, rot, Vec3::new(1.26, 0.25, 1.26), Vec4::new(0.35, 0.22, 0.12, 1.0), 0.0));
    }
    let aimed = world.players.each_ref().map(|p| p.as_ref().and_then(|p| world.pick_hook(p.pos, p.facing)));
    for &sim::level::Hook { pos: hook, group } in &world.level.hooks {
        // 꺼진 고리는 스위치와 같은 색으로 작게, 지금 걸 수 있는 고리는 크고 밝게 그린다.
        let (size, color) = match group {
            _ if aimed.contains(&Some(hook)) => (1.5, Vec4::new(0.4, 1.0, 1.0, 1.0)),
            Some(g) if !world.level.group_on(g, world.tick) => (0.6, group_color(g).extend(1.0)),
            _ => (1.0, Vec4::new(0.15, 0.45, 0.6, 1.0)),
        };
        let rot = heading(world, hook);
        for (offset, bar) in [
            (Vec3::Y * 0.5, Vec3::new(1.2, 0.2, 0.2)),
            (Vec3::NEG_Y * 0.5, Vec3::new(1.2, 0.2, 0.2)),
            (Vec3::X * 0.5, Vec3::new(0.2, 1.2, 0.2)),
            (Vec3::NEG_X * 0.5, Vec3::new(0.2, 1.2, 0.2)),
        ] {
            cubes.push(cube(hook + rot * offset * size, rot, bar * size, color, 0.0));
        }
    }
    for p in world.players.iter().flatten() {
        let Some((hook, _)) = p.hook else { continue };
        let from = p.prev_pos.lerp(p.pos, t);
        let rope = hook - from;
        let rot = Quat::from_rotation_arc(Vec3::Z, rope.normalize_or(Vec3::Z));
        let size = Vec3::new(0.12, 0.12, rope.length());
        cubes.push(cube(from + rope / 2.0, rot, size, Vec4::new(0.95, 0.95, 0.8, 1.0), 0.0));
    }
}

fn draw_enemies(cubes: &mut Vec<Cube>, world: &World, t: f32) {
    for e in world.level.enemies.iter().filter(|e| e.alive) {
        let pos = e.prev_pos.lerp(e.pos, t);
        let mut part = |offset: Vec3, rot: Quat, size: Vec3, color: Vec3| {
            cubes.push(cube(pos + offset, rot, size, color.extend(1.0), 0.0));
        };
        match e.kind {
            // 납작한 머리: 밟아도 된다
            EnemyKind::Chaser => {
                part(Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.1, 0.9, 1.1), Vec3::new(0.45, 0.2, 0.5));
                part(Vec3::Y * 0.5, Quat::IDENTITY, Vec3::new(1.4, 0.2, 1.4), Vec3::new(0.7, 0.4, 0.75));
            }
            // 솟은 가시: 밟으면 안 된다
            EnemyKind::Spiky => {
                part(Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.9), Vec3::new(0.2, 0.2, 0.25));
                for side in [-0.3_f32, 0.0, 0.3] {
                    let lift = 0.6 - side.abs() * 0.4;
                    let tilt = Quat::from_rotation_z(-side);
                    part(Vec3::new(side, lift, 0.0), tilt, Vec3::new(0.12, 0.7, 0.12), Vec3::new(0.9, 0.1, 0.1));
                }
            }
        }
    }
}

fn draw_player(cubes: &mut Vec<Cube>, world: &World, i: usize, p: &Player, pos: Vec3) {
    // 3D 점프의 착지점을 읽을 수 있게 발밑에 그림자를 둔다.
    if let Some(sim::level::Ground { dist, normal: n, .. }) = world.level.ground_below(pos) {
        let size = (1.1 - dist * 0.04).max(0.4);
        let at = pos - Vec3::Y * dist + n * 0.03;
        let rot = Quat::from_rotation_arc(Vec3::Y, n);
        cubes.push(cube(at, rot, Vec3::new(size, 0.02, size), Vec4::new(0.08, 0.08, 0.1, 1.0), 0.0));
    }
    // 맞은 뒤 무적인 동안 깜박인다.
    if p.active() && p.invulnerable / 4 % 2 == 1 {
        return;
    }
    let mut rot = Quat::from_rotation_y((-p.facing.x).atan2(-p.facing.z));
    if p.rolling {
        rot *= Quat::from_rotation_x(-(world.tick as f32) * DT * p.speed() / RADIUS);
    }
    if p.dash > 0 || p.launched > 0 {
        // 대시와 튀어 나가기의 잔상. 뒤로 갈수록 작아진다.
        let color = if p.dash > 0 { Vec3::new(1.0, 1.0, 0.5) } else { Vec3::new(0.4, 1.0, 1.0) };
        let back = -p.vel.normalize_or(p.facing);
        for i in 1..=5 {
            let i = i as f32;
            // 카메라가 뒤에 있으므로 캐릭터를 가리지 않게 양옆에 그린다.
            for side in [-0.8, 0.8] {
                let at = pos + back * i * 0.8 + rot * Vec3::X * side;
                cubes.push(cube(at, rot, Vec3::splat(0.6 - i * 0.09), color.extend(1.0), 0.0));
            }
        }
    }
    let mut part = |offset: Vec3, size: Vec3, color: Vec3| {
        cubes.push(cube(pos + rot * offset, rot, size, color.extend(1.0), 0.0));
    };
    let white = Vec3::splat(0.95);
    // 색과 실루엣을 모두 다르게 한다: 1P는 넓적한 몸에 귀 둘, 2P는 길쭉한 몸에 볏 하나.
    if i == 0 {
        let orange = Vec3::new(0.95, 0.38, 0.1);
        part(Vec3::ZERO, Vec3::new(0.9, 0.8, 0.8), orange);
        part(Vec3::new(-0.3, 0.6, 0.0), Vec3::new(0.2, 0.45, 0.2), orange);
        part(Vec3::new(0.3, 0.6, 0.0), Vec3::new(0.2, 0.45, 0.2), orange);
        part(Vec3::new(0.0, 0.1, -0.4), Vec3::new(0.6, 0.2, 0.1), white);
    } else {
        let blue = Vec3::new(0.1, 0.35, 0.95);
        part(Vec3::new(0.0, 0.15, 0.0), Vec3::new(0.6, 1.2, 0.6), blue);
        part(Vec3::new(0.0, 0.85, 0.1), Vec3::new(0.12, 0.4, 0.8), blue);
        part(Vec3::new(0.0, 0.4, -0.3), Vec3::new(0.45, 0.2, 0.1), white);
        if p.gliding {
            part(Vec3::new(0.0, 1.3, 0.0), Vec3::new(2.4, 0.1, 0.9), Vec3::new(0.3, 0.9, 1.0));
        }
    }
}

fn main() {
    // `--demo`: 두 캐릭터가 자동으로 코스를 달린다.
    let demo = std::env::args().any(|a| a == "--demo");
    let pads = Gilrs::new().inspect_err(|e| eprintln!("패드를 사용할 수 없습니다: {e}")).ok();
    let mut app = App {
        window: None,
        renderer: None,
        pads,
        keys: HashSet::new(),
        devices: [None, None],
        world: World::new(Level::greybox()),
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
    let event_loop = EventLoop::new().expect("창 시스템에 연결할 수 없습니다");
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut app).expect("이벤트 루프 오류");
}
