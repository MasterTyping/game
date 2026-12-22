//! 기본 도형을 조립한 모형과 배경.

use glam::{Mat4, Quat, Vec3, Vec4};
use sim::level::{EnemyKind, Hook, Lesson, Level, Look, SwitchKind};
use sim::{DT, FLIP_TICKS, Player, RADIUS, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::Device;
use crate::render::{GLOW, Instance, PLAIN, SKY, TERRAIN};
use crate::shapes::Shape::{self, *};

const WHITE: u32 = 0xfff8ea;
const DARK: u32 = 0x2b2438;

/// 그림판에서 고른 색(sRGB)을 셰이더가 쓰는 선형 색으로 바꾼다.
fn hex(rgb: u32) -> Vec3 {
    let channel = |shift: u32| ((rgb >> shift & 0xff) as f32 / 255.0).powf(2.2);
    Vec3::new(channel(16), channel(8), channel(0))
}

/// 한 기준점을 중심으로 부품을 붙인다. 앞은 -Z다.
struct Rig<'a> {
    out: &'a mut Vec<Instance>,
    at: Vec3,
    rot: Quat,
    material: u32,
}

impl<'a> Rig<'a> {
    fn new(out: &'a mut Vec<Instance>, at: Vec3, rot: Quat) -> Self {
        Self { out, at, rot, material: PLAIN }
    }

    fn turned(&mut self, shape: Shape, offset: Vec3, turn: Quat, size: Vec3, color: Vec3) {
        self.out.push(instance(shape, self.at + self.rot * offset, self.rot * turn, size, color.extend(1.0), self.material));
    }

    fn part(&mut self, shape: Shape, offset: [f32; 3], size: [f32; 3], color: u32) {
        self.turned(shape, offset.into(), Quat::IDENTITY, size.into(), hex(color));
    }

    /// 좌우 대칭인 부품 한 쌍.
    fn pair(&mut self, shape: Shape, offset: [f32; 3], size: [f32; 3], color: u32) {
        let [x, y, z] = offset;
        self.part(shape, [x, y, z], size, color);
        self.part(shape, [-x, y, z], size, color);
    }
}

fn instance(shape: Shape, at: Vec3, rot: Quat, size: Vec3, color: Vec4, material: u32) -> Instance {
    Instance { model: Mat4::from_scale_rotation_translation(size, rot, at), color, material, shape: shape as u32, pad: [0; 2] }
}

fn facing(dir: Vec3) -> Quat {
    Quat::from_rotation_y((-dir.x).atan2(-dir.z))
}

/// 코스 방향으로 놓인 물체의 회전.
fn heading(level: &Level, at: Vec3) -> Quat {
    facing(level.dir(level.progress(at)))
}

/// 스위치와 그것이 움직이는 문, 고리, 상자는 같은 색이다.
fn group_color(group: usize) -> Vec3 {
    const COLORS: [u32; 11] = [
        0xe8505b, 0x3fbf6b, 0xa566e0, 0x2fb5d8, 0xf2b632, 0xf0709e, 0x5b7cf0, 0x9a7b63, 0xa8cf3a, 0xf08a5d, 0x3aa99f,
    ];
    hex(COLORS[group % COLORS.len()])
}

/// 순서 퍼즐의 기호. 색을 구별하기 어려워도 모양으로 알 수 있다.
fn symbol(order: usize) -> (Shape, Vec3, Vec3) {
    [
        (Ball, hex(0xe8433f), Vec3::splat(1.3)),
        (Cone, hex(0xffc928), Vec3::new(1.3, 1.6, 1.3)),
        (Box, hex(0x3d7df0), Vec3::new(1.9, 0.6, 0.6)),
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
        Lesson::DoubleJump => ["JUMP TWICE", jump],
        Lesson::Dash => ["DASH", dash],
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

fn text(out: &mut Vec<Instance>, text: &str, center: Vec3, across: Vec3, color: u32) {
    const DOT: f32 = 0.24;
    let rot = Quat::from_rotation_arc(Vec3::X, across);
    let mut rig = Rig::new(out, center, rot);
    let left = -(text.len() as f32 * 4.0 - 2.0) / 2.0;
    for (i, c) in text.bytes().enumerate().filter(|(_, c)| c.is_ascii_uppercase()) {
        let glyph = FONT[usize::from(c - b'A')];
        for bit in (0..15).filter(|bit| glyph >> (14 - bit) & 1 == 1) {
            let (row, column) = (bit / 3, bit % 3);
            rig.part(Box, [(left + (i * 4 + column) as f32) * DOT, (2.0 - row as f32) * DOT, 0.0], [DOT; 3], color);
        }
    }
}

/// 같은 번호면 늘 같은 0~1 사이 값.
fn random(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    x = (x ^ x >> 15).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ x >> 12).wrapping_mul(0x297a_2d39);
    ((x ^ x >> 15) >> 8) as f32 / (1 << 24) as f32
}

/// 움직이지 않는 배경. 레벨마다 한 번만 만든다.
pub fn scenery(level: &Level) -> Vec<Instance> {
    let mut out = vec![];
    out.push(instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::ONE, SKY));
    let mut seed = 0;
    let mut next = || {
        seed += 1;
        random(seed)
    };
    for b in level.blocks.iter().filter(|b| matches!(b.look, Look::Floor | Look::Slope)) {
        let mut rig = Rig::new(&mut out, b.center, b.rot);
        let length = b.half.z * 2.0;
        // 섬처럼 보이도록 바닥 밑에 거꾸로 선 바위를 단다.
        let roots = (length / 9.0).ceil();
        for i in 0..roots as u32 {
            let z = -b.half.z + length * (i as f32 + 0.5) / roots;
            let width = b.half.x * (1.3 + next() * 0.4);
            let drop = 3.0 + b.half.x * (0.5 + next() * 0.7);
            let rock = hex(if next() < 0.5 { 0x9c7153 } else { 0x86604a });
            let flip = Quat::from_rotation_x(PI) * Quat::from_rotation_y(next() * TAU);
            let size = Vec3::new(width, drop, (length / roots).max(width * 0.6));
            rig.turned(Cone, Vec3::new(0.0, -b.half.y - drop / 2.0 + 0.1, z), flip, size, rock);
        }
        // 달리는 길을 가리지 않게 가장자리에만 심는다.
        for i in 0..(length / 2.5) as u32 {
            for side in [-1.0, 1.0] {
                let at = [side * (b.half.x - 0.3 - next() * 0.3), b.half.y, -b.half.z + 1.0 + i as f32 * 2.5 + next()];
                let [x, y, z] = at;
                match (next() * 6.0) as u32 {
                    0 | 1 => {
                        for lean in [-0.12, 0.0, 0.12] {
                            rig.part(Cone, [x + lean, y + 0.22, z + lean], [0.14, 0.45 - lean.abs(), 0.14], 0x4f9e3c);
                        }
                    }
                    2 => {
                        let petal = [0xffd84a, 0xff8fb0, 0xf7f4ff][(next() * 3.0) as usize % 3];
                        rig.part(Cylinder, [x, y + 0.2, z], [0.05, 0.4, 0.05], 0x4f9e3c);
                        rig.part(Ball, [x, y + 0.42, z], [0.3, 0.12, 0.3], petal);
                        rig.part(Ball, [x, y + 0.48, z], [0.12, 0.1, 0.12], 0xf2a02c);
                    }
                    3 => rig.part(Rock, [x, y + 0.08, z], [0.5, 0.35, 0.45], 0xa99a8c),
                    _ => {}
                }
            }
        }
    }
    // 멀리 떠 있는 섬. 발판으로 착각하지 않게 길에서 떨어뜨리고 낮춘다.
    for i in 0..(level.length() / 16.0) as u32 {
        let s = i as f32 * 16.0;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let out_way = level.dir(s).cross(Vec3::Y) * side * (30.0 + next() * 45.0);
        islet(&mut out, level.at(s) + out_way - Vec3::Y * (4.0 + next() * 16.0), 5.0 + next() * 7.0, next() * TAU);
        let far = level.dir(s).cross(Vec3::Y) * -side * (70.0 + next() * 120.0);
        cloud(&mut out, level.at(s) + far + Vec3::Y * (next() * 50.0 - 12.0), 8.0 + next() * 14.0);
        // 아래쪽 구름 바다
        let drift = level.dir(s).cross(Vec3::Y) * (next() - 0.5) * 160.0;
        cloud(&mut out, level.at(s) + drift - Vec3::Y * (45.0 + next() * 15.0), 18.0 + next() * 16.0);
    }
    out
}

fn islet(out: &mut Vec<Instance>, at: Vec3, size: f32, turn: f32) {
    let mut rig = Rig::new(out, at, Quat::from_rotation_y(turn));
    let flip = Quat::from_rotation_x(PI);
    rig.turned(Cone, Vec3::NEG_Y * size * 0.5, flip, Vec3::new(size, size, size * 0.9), hex(0x8f684e));
    rig.part(Cylinder, [0.0, 0.05, 0.0], [size * 1.06, 0.7, size * 0.96], 0x7cc04f);
    for (x, z, tall) in [(-0.2, 0.1, 1.0), (0.22, -0.12, 0.75)] {
        let tall = tall * size * 0.55;
        let (x, z) = (x * size, z * size);
        rig.part(Cylinder, [x, tall * 0.2, z], [tall * 0.12, tall * 0.5, tall * 0.12], 0x7a4f36);
        for (lift, wide) in [(0.5, 0.62), (0.75, 0.5), (0.98, 0.34)] {
            rig.part(Cone, [x, tall * lift + 0.3, z], [tall * wide, tall * 0.42, tall * wide], 0x3f8f58);
        }
    }
}

fn cloud(out: &mut Vec<Instance>, at: Vec3, size: f32) {
    let mut rig = Rig { material: GLOW, ..Rig::new(out, at, Quat::IDENTITY) };
    for (x, y, wide) in [(0.0, 0.08, 1.0), (-0.55, 0.0, 0.7), (0.6, 0.0, 0.75), (0.2, 0.2, 0.6)] {
        rig.part(Ball, [x * size, y * size, x * size * 0.2], [wide * size, wide * size * 0.42, wide * size * 0.7], 0xf4f6f8);
    }
}

/// 매 프레임 바뀌는 모든 것.
pub fn actors(world: &World, t: f32, devices: [Option<Device>; 2]) -> Vec<Instance> {
    let mut out = vec![];
    let time = (world.tick as f32 + t) * DT;
    blocks(&mut out, world);
    for sign in &world.level.signs {
        // 혼자면 비어 있는 자리의 안내는 필요 없다.
        if world.players[sign.player].is_some() {
            let [action, button] = lesson_text(sign.lesson, devices[sign.player]);
            text(&mut out, action, sign.pos + Vec3::Y * 0.8, sign.across, DARK);
            text(&mut out, button, sign.pos - Vec3::Y * 0.8, sign.across, 0xf05a28);
        }
    }
    switches(&mut out, world, time);
    puzzles(&mut out, world, t);
    for e in world.level.enemies.iter().filter(|e| e.alive) {
        let pos = e.prev_pos.lerp(e.pos, t);
        shadow(&mut out, world, pos, 1.1);
        match e.kind {
            EnemyKind::Chaser => mushroom(&mut out, pos, heading(&world.level, pos), time),
            EnemyKind::Spiky => urchin(&mut out, pos, time),
        }
    }
    for shot in &world.shots {
        let color = if shot.owner == 0 { 0xffb52e } else { 0x4fe3ff };
        let mut rig = Rig { material: GLOW, ..Rig::new(&mut out, shot.prev_pos.lerp(shot.pos, t), Quat::IDENTITY) };
        rig.part(Ball, [0.0; 3], [0.45; 3], color);
    }
    let players = || world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?)));
    for (i, p) in players() {
        player(&mut out, world, i, p, p.prev_pos.lerp(p.pos, t), time);
    }
    // 반투명한 것은 불투명한 것을 모두 그린 뒤에 그린다. 막은 버블보다 나중이다.
    for (_, p) in players().filter(|(_, p)| !p.active()) {
        let color = Vec4::new(0.6, 0.9, 1.0, 0.35);
        out.push(instance(Ball, p.prev_pos.lerp(p.pos, t), Quat::IDENTITY, Vec3::splat(2.3), color, GLOW));
    }
    for b in world.level.blocks.iter().filter(|b| b.look == Look::Barrier) {
        out.push(instance(Box, b.center, b.rot, b.half * 2.0, Vec4::new(0.75, 0.92, 1.0, 0.13), GLOW));
    }
    out
}

fn blocks(out: &mut Vec<Instance>, world: &World) {
    for b in &world.level.blocks {
        let size = b.half * 2.0;
        let mut rig = Rig::new(out, b.center, b.rot);
        match b.look {
            Look::Floor | Look::Slope => {
                rig.material = TERRAIN;
                let grass = if b.look == Look::Floor { 0x8ccf55 } else { 0xb5d154 };
                rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, hex(grass));
            }
            Look::Prop => rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, hex(0xb9a48e)),
            Look::Goal => {
                rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, hex(0xffcf3f));
                for i in -5..=5 {
                    let x = i as f32 * 2.0;
                    let color = if i % 2 == 0 { 0xf0596a } else { WHITE };
                    rig.turned(Cone, Vec3::new(x, -1.2, 0.0), Quat::from_rotation_x(PI), Vec3::new(1.5, 1.5, 0.3), hex(color));
                }
            }
            Look::Crystal => {
                rig.material = GLOW;
                // 부서질 것처럼 보이는 삐죽한 수정 무리
                let count = (size.x / 1.1) as i32;
                for i in 0..count {
                    let x = -b.half.x + size.x * (i as f32 + 0.5) / count as f32;
                    let tall = size.y * (0.75 + 0.3 * random(i as u32));
                    let lean = Quat::from_rotation_z((random(i as u32 + 40) - 0.5) * 0.25);
                    let color = hex(if i % 2 == 0 { 0x7fe9f5 } else { 0x4cc4e8 });
                    rig.turned(Rock, Vec3::new(x, (tall - size.y) / 2.0, 0.0), lean, Vec3::new(1.7, tall, 1.2), color);
                }
            }
            Look::Gate(group) => {
                let color = group_color(group);
                rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, color);
                // 테두리와 줄무늬로 바닥이나 바위와 구별한다.
                let bridge = size.z > size.y;
                let count = if bridge { (size.z / 3.0) as i32 } else { 3 };
                for i in 0..count {
                    let along = (i as f32 + 0.5) / count as f32 - 0.5;
                    let (at, bar) = if bridge {
                        (Vec3::new(0.0, 0.0, along * size.z), Vec3::new(size.x + 0.3, size.y + 0.12, 0.35))
                    } else {
                        (Vec3::new(0.0, along * size.y, 0.0), Vec3::new(size.x + 0.02, 0.4, size.z + 0.3))
                    };
                    rig.turned(Box, at, Quat::IDENTITY, bar, color * 0.45);
                }
            }
            Look::Barrier => {}
        }
    }
}

fn switches(out: &mut Vec<Instance>, world: &World, time: f32) {
    for s in &world.level.switches {
        let on = s.on_until >= world.tick;
        let color = group_color(s.group);
        for at in sim::spots(s, world.solo()) {
            let mut rig = Rig { material: GLOW, ..Rig::new(out, at, heading(&world.level, at)) };
            if let Some(order) = s.order {
                let (shape, color, size) = symbol(order);
                let color = if s.on_until > 0 { Vec3::ONE } else { color };
                rig.turned(shape, Vec3::ZERO, Quat::IDENTITY, size, color);
                continue;
            }
            match s.kind {
                SwitchKind::Target => {
                    // 정면을 보는 과녁. 맞으면 하얗게 켜진다.
                    let face = Quat::from_rotation_x(FRAC_PI_2);
                    let bob = Vec3::Y * (time * 2.0).sin() * 0.12;
                    let rings = [(1.7, color), (1.2, hex(WHITE)), (0.7, color)];
                    for (i, (wide, ring)) in rings.into_iter().enumerate() {
                        let ring = if on { Vec3::ONE } else { ring };
                        let size = Vec3::new(wide, 0.25 + i as f32 * 0.08, wide);
                        rig.turned(Cylinder, bob, face, size, ring);
                    }
                }
                SwitchKind::Plate => {
                    let lift = if on { 0.04 } else { 0.14 };
                    rig.part(Cylinder, [0.0, 0.03, 0.0], [3.2, 0.1, 3.2], 0x6b5a52);
                    let top = if on { color.lerp(Vec3::ONE, 0.75) } else { color };
                    rig.turned(Cylinder, Vec3::Y * lift, Quat::IDENTITY, Vec3::new(2.6, 0.2, 2.6), top);
                }
            }
        }
    }
}

fn puzzles(out: &mut Vec<Instance>, world: &World, t: f32) {
    for board in &world.level.boards {
        let mut rig = Rig::new(out, board.pos, Quat::from_rotation_arc(Vec3::X, board.across));
        rig.part(Box, [0.0, 0.0, -0.6], [7.8, 3.2, 0.25], 0x8a5a3c);
        rig.part(Box, [0.0, 0.0, -0.5], [7.2, 2.6, 0.25], DARK);
        rig.material = GLOW;
        // 왼쪽부터 쏠 순서다. 맞힌 것은 하얗게 바뀐다.
        for order in 0..3 {
            let (shape, color, size) = symbol(order);
            let color = if order < world.sequence_done(board.group) { Vec3::ONE } else { color };
            rig.turned(shape, Vec3::X * (order as f32 - 1.0) * 2.4, Quat::IDENTITY, size, color);
        }
    }
    for c in &world.level.crates {
        let pos = c.prev_pos.lerp(c.pos, t);
        if !c.held {
            shadow(out, world, pos, 1.2);
        }
        let mut rig = Rig::new(out, pos, heading(&world.level, pos));
        rig.part(Box, [0.0; 3], [1.12; 3], 0xc98f55);
        for y in [-0.5, 0.5] {
            rig.part(Box, [0.0, y, 0.0], [1.24, 0.2, 1.24], 0x8a5a34);
        }
        rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.2, 0.4, 1.2), group_color(c.group));
    }
    let aimed = world.players.each_ref().map(|p| p.as_ref().and_then(|p| world.pick_hook(p.pos, p.facing)));
    for &Hook { pos, group } in &world.level.hooks {
        // 꺼진 고리는 스위치와 같은 색으로 작게, 지금 걸 수 있는 고리는 크고 밝게 그린다.
        let (size, color) = match group {
            _ if aimed.contains(&Some(pos)) => (2.6, hex(0xfff27a)),
            Some(g) if !world.level.group_on(g, world.tick) => (1.0, group_color(g) * 0.6),
            _ => (1.8, hex(0xf0a93a)),
        };
        let mut rig = Rig { material: GLOW, ..Rig::new(out, pos, heading(&world.level, pos)) };
        rig.turned(Ring, Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), Vec3::new(size, size * 1.6, size), color);
    }
    for p in world.players.iter().flatten() {
        let Some((hook, _)) = p.hook else { continue };
        let from = p.prev_pos.lerp(p.pos, t);
        let rope = hook - from;
        let rot = Quat::from_rotation_arc(Vec3::Y, rope.normalize_or(Vec3::Y));
        let mut rig = Rig::new(out, from + rope / 2.0, rot);
        rig.part(Cylinder, [0.0; 3], [0.1, rope.length(), 0.1], 0xf6e2b0);
    }
}

/// 3D 점프의 착지점을 읽을 수 있게 발밑에 그림자를 둔다.
fn shadow(out: &mut Vec<Instance>, world: &World, pos: Vec3, size: f32) {
    if let Some(ground) = world.level.ground_below(pos) {
        let size = size * (1.0 - ground.dist * 0.04).max(0.4);
        let at = pos - Vec3::Y * ground.dist + ground.normal * 0.03;
        let rot = Quat::from_rotation_arc(Vec3::Y, ground.normal);
        out.push(instance(Cylinder, at, rot, Vec3::new(size, 0.02, size), hex(0x24402c).extend(1.0), PLAIN));
    }
}

/// 밟아도 되는 적: 넓고 폭신한 갓
fn mushroom(out: &mut Vec<Instance>, pos: Vec3, rot: Quat, time: f32) {
    let squash = 1.0 + (time * 9.0).sin() * 0.06;
    let mut rig = Rig::new(out, pos - Vec3::Y * 0.6, rot);
    rig.part(Cylinder, [0.0, 0.35, 0.0], [0.7, 0.7, 0.7], 0xf3e2c4);
    rig.part(Ball, [0.0, 0.8 * squash, 0.0], [1.6, 0.95 * squash, 1.6], 0x9a5cc6);
    for (x, z) in [(0.45, 0.3), (-0.4, 0.35), (0.0, -0.5), (0.1, 0.05)] {
        let y = 0.8 * squash + 0.45 - (x * x + z * z) * 0.45;
        rig.part(Ball, [x, y, z], [0.32, 0.14, 0.32], WHITE);
    }
    // 플레이어는 코스 뒤쪽에서 오므로 얼굴은 +Z를 본다.
    rig.pair(Ball, [0.15, 0.42, 0.34], [0.12, 0.18, 0.08], DARK);
}

/// 밟으면 안 되는 적: 사방으로 뻗은 가시
fn urchin(out: &mut Vec<Instance>, pos: Vec3, time: f32) {
    let mut rig = Rig::new(out, pos, Quat::from_rotation_y(time * 1.5));
    rig.part(Ball, [0.0; 3], [0.85; 3], 0x3a3350);
    for i in 0..18 {
        // 황금각으로 돌리며 놓으면 구면에 고르게 퍼진다.
        let y: f32 = 1.0 - (i as f32 + 0.5) / 9.0;
        let (sin, cos) = (i as f32 * 2.399_963).sin_cos();
        let dir = Vec3::new(cos, 0.0, sin) * (1.0 - y * y).sqrt() + Vec3::Y * y;
        let turn = Quat::from_rotation_arc(Vec3::Y, dir);
        rig.turned(Cone, dir * 0.55, turn, Vec3::new(0.2, 0.5, 0.2), hex(0xe8433f));
    }
}

fn player(out: &mut Vec<Instance>, world: &World, i: usize, p: &Player, pos: Vec3, time: f32) {
    shadow(out, world, pos, 1.1);
    // 맞은 뒤 무적인 동안 깜박인다.
    if p.active() && p.invulnerable / 4 % 2 == 1 {
        return;
    }
    let mut rot = facing(p.facing);
    if p.dash > 0 || p.launched > 0 {
        // 대시와 튀어 나가기의 잔상. 뒤로 갈수록 작아진다.
        let color = hex(if p.dash > 0 { 0xffe14d } else { 0x6ff2ff });
        let back = -p.vel.normalize_or(p.facing);
        for i in 1..=5 {
            let i = i as f32;
            // 카메라가 뒤에 있으므로 캐릭터를 가리지 않게 양옆에 그린다.
            for side in [-0.8, 0.8] {
                let at = pos + back * i * 0.8 + rot * Vec3::X * side;
                out.push(instance(Ball, at, rot, Vec3::splat(0.6 - i * 0.09), color.extend(1.0), GLOW));
            }
        }
    }
    if p.rolling {
        rot *= Quat::from_rotation_x(-time * p.speed() / RADIUS);
    } else if p.flip > 0 {
        rot *= Quat::from_rotation_x(-TAU * (1.0 - p.flip as f32 / FLIP_TICKS as f32));
    } else if p.hook.is_some() || p.dash > 0 {
        rot *= Quat::from_rotation_x(-0.6);
    }
    let stride = if p.ground.is_some() { (time * 22.0).sin() * (p.speed() / 12.0).min(1.0) } else { 0.8 };
    let mut rig = Rig::new(out, pos, rot);
    if i == 0 { bear(&mut rig, p, world, stride) } else { bird(&mut rig, p, stride, time) }
}

/// 1P: 둥글고 넓은 곰. 모형은 `assets/bear.py`가 만든다.
fn bear(rig: &mut Rig, p: &Player, world: &World, stride: f32) {
    rig.turned(BearBody, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    let raised = p.hook.is_some() || world.level.crates.iter().any(|c| c.held);
    for side in [-1.0, 1.0] {
        // 오른쪽 부품을 뒤집어 왼쪽에도 쓴다.
        let mirror = Vec3::new(side, 1.0, 1.0);
        let swing = stride * side * 0.8;
        // 상자를 들거나 매달리면 팔을 올린다.
        let arm = if raised {
            Quat::from_rotation_z(side * 0.35) * Quat::from_rotation_x(PI)
        } else {
            Quat::from_rotation_x(swing)
        };
        rig.turned(BearArm, Vec3::new(side * 0.36, 0.16, 0.0), arm, mirror, Vec3::ONE);
        rig.turned(BearLeg, Vec3::new(side * 0.23, -0.22, 0.0), Quat::from_rotation_x(-swing), mirror, Vec3::ONE);
    }
}

/// 2P: 날씬하고 볏이 솟은 새
fn bird(rig: &mut Rig, p: &Player, stride: f32, time: f32) {
    const FEATHER: u32 = 0x2f8fe8;
    const DEEP: u32 = 0x1c5cb8;
    const BEAK: u32 = 0xffb62e;
    rig.part(Ball, [0.0, 0.02, 0.0], [0.72, 0.98, 0.7], FEATHER);
    rig.part(Ball, [0.0, -0.04, -0.12], [0.54, 0.76, 0.52], WHITE);
    rig.part(Ball, [0.0, 0.66, -0.04], [0.6, 0.58, 0.58], FEATHER);
    let beak = Quat::from_rotation_x(-FRAC_PI_2);
    rig.turned(Cone, Vec3::new(0.0, 0.62, -0.42), beak, Vec3::new(0.22, 0.32, 0.16), hex(BEAK));
    rig.pair(Ball, [0.15, 0.74, -0.27], [0.12, 0.17, 0.08], DARK);
    for (z, tall) in [(-0.05, 0.42), (0.1, 0.55), (0.25, 0.4)] {
        rig.turned(Cone, Vec3::new(0.0, 0.98, z), Quat::from_rotation_x(0.5), Vec3::new(0.14, tall, 0.18), hex(0xffd23f));
    }
    // 뒤에서 보이는 꽁지깃
    for turn in [-0.45, 0.0, 0.45] {
        let tail = Quat::from_rotation_y(turn) * Quat::from_rotation_x(1.9);
        rig.turned(Ball, Vec3::new(turn * 0.4, -0.15, 0.5), tail, Vec3::new(0.2, 0.6, 0.08), hex(DEEP));
    }
    rig.part(Ring, [0.0, 0.36, 0.0], [0.62, 1.4, 0.6], 0xe8433f);
    for side in [-1.0, 1.0] {
        if p.gliding || p.hook.is_some() {
            // 활짝 편 날개
            let flap = side * (0.12 + (time * 7.0).sin() * 0.08);
            let turn = Quat::from_rotation_z(flap);
            rig.turned(Ball, Vec3::new(side * 0.95, 0.3, 0.05), turn, Vec3::new(1.5, 0.12, 0.6), hex(FEATHER));
            rig.turned(Ball, Vec3::new(side * 1.25, 0.32, 0.25), turn, Vec3::new(1.1, 0.08, 0.5), hex(DEEP));
        } else {
            let turn = Quat::from_rotation_z(side * 0.25);
            rig.turned(Ball, Vec3::new(side * 0.4, 0.05, 0.06), turn, Vec3::new(0.16, 0.66, 0.46), hex(DEEP));
        }
        rig.part(Ball, [side * 0.16, -0.45, -0.05 - stride * side * 0.22], [0.2, 0.1, 0.34], BEAK);
    }
}
